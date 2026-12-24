//! JamesDSP backend for Vortex Music.
//!
//! The DSP core is libjamesdsp (C, GPL-3.0, by James Fung, vendored in
//! third_party/libjamesdsp from JDSP4Linux). Rust talks to it through
//! third_party/jdsp_shim.c (opaque handle; the JamesDSPLib struct is
//! ~2.7 MB and never mirrored here).
//!
//! Sits in the Bridge after the equalizer, before reverb/stereo/limiter,
//! so one DSP covers both songs in a crossfade. Frames accumulate into
//! 512-frame blocks (libjamesdsp processes blocks, not samples); that
//! adds ~11 ms at 48 kHz, inaudible for music playback.

use std::ffi::c_void;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

mod ffi {
    use std::ffi::c_void;
    unsafe extern "C" {
        pub fn jdsp_create(block_size_max: i32, sample_rate: f32) -> *mut c_void;
        pub fn jdsp_process(handle: *mut c_void, input: *const f32, out: *mut f32, n: u32);
        #[allow(dead_code)]
        pub fn jdsp_set_post_gain_db(handle: *mut c_void, gain_db: f64);
        pub fn jdsp_destroy(handle: *mut c_void);
    }
}

/// Shared on/off switch the UI will flip (atomics: the device thread
/// never waits on a lock, same pattern as EqParams).
pub struct JdspParams {
    pub enabled: AtomicBool,
}

impl Default for JdspParams {
    fn default() -> Self {
        // On by default until the settings toggle lands (step 2), so the
        // backend path is exercised in every test build.
        Self { enabled: AtomicBool::new(true) }
    }
}

const BLOCK: usize = 512; // frames per libjamesdsp call

pub struct Jdsp {
    handle: *mut c_void,
    params: Arc<JdspParams>,
    channels: usize,
    in_buf: Vec<f32>,
    out_buf: Vec<f32>,
    fill: usize, // frames accumulated in in_buf
    read: usize, // frames already handed out from out_buf
    primed: bool,
}

// The handle is only ever touched from the Bridge's device thread.
unsafe impl Send for Jdsp {}

impl Jdsp {
    pub fn new(params: Arc<JdspParams>, rate: u32, channels: u16) -> Self {
        let handle = unsafe { ffi::jdsp_create(BLOCK as i32, rate as f32) };
        let ch = (channels.max(1)) as usize;
        Self {
            handle,
            params,
            channels: ch,
            in_buf: vec![0.0; BLOCK * ch],
            out_buf: vec![0.0; BLOCK * ch],
            fill: 0,
            read: BLOCK, // nothing to hand out yet
            primed: false,
        }
    }

    /// Process one frame in place (frame.len() == channels).
    pub fn process(&mut self, frame: &mut [f32]) {
        // libjamesdsp is interleaved stereo only; other layouts pass through.
        if self.handle.is_null() || self.channels != 2 || !self.params.enabled.load(Ordering::Relaxed) {
            return;
        }
        let ch = self.channels.min(frame.len());
        self.in_buf[self.fill * ch..self.fill * ch + ch].copy_from_slice(&frame[..ch]);
        self.fill += 1;
        if self.fill == BLOCK {
            // libjamesdsp is stereo; mono frames are duplicated by the
            // shim contract (n = frames, interleaved L/R). For non-stereo
            // devices we still pass the buffer as-is: Bridge devices are
            // stereo in practice, mono gets the left channel processed.
            unsafe {
                ffi::jdsp_process(
                    self.handle,
                    self.in_buf.as_ptr(),
                    self.out_buf.as_mut_ptr(),
                    BLOCK as u32,
                );
            }
            self.fill = 0;
            self.read = 0;
            self.primed = true;
        }
        if self.primed && self.read < BLOCK {
            frame[..ch].copy_from_slice(&self.out_buf[self.read * ch..self.read * ch + ch]);
            self.read += 1;
        } else {
            frame.iter_mut().for_each(|s| *s = 0.0);
        }
    }
}

impl Drop for Jdsp {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe { ffi::jdsp_destroy(self.handle) };
            self.handle = std::ptr::null_mut();
        }
    }
}

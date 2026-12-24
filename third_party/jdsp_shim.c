/* Thin C shim over libjamesdsp so Rust never needs the 2.7 MB JamesDSPLib
 * struct layout. Rust holds an opaque pointer.
 * libjamesdsp is GPL-3.0 (James Fung), vendored from JDSP4Linux. */
#include <stdlib.h>
#include <string.h>
#include "jdsp/jdsp_header.h"

static int g_global_init = 0;

void *jdsp_create(int block_size_max, float sample_rate) {
    if (!g_global_init) {
        JamesDSPGlobalMemoryAllocation();
        g_global_init = 1;
    }
    JamesDSPLib *jdsp = (JamesDSPLib *)calloc(1, sizeof(JamesDSPLib));
    if (!jdsp) return NULL;
    JamesDSPInit(jdsp, block_size_max, sample_rate);
    return jdsp;
}

/* Interleaved stereo float32 in -> out, n frames. */
void jdsp_process(void *handle, const float *in, float *out, unsigned int n) {
    JamesDSPLib *jdsp = (JamesDSPLib *)handle;
    if (!jdsp || !jdsp->processFloatMultiplexd) return;
    /* libjamesdsp does not take const input; copy if in == out is handled by caller */
    jdsp->processFloatMultiplexd(jdsp, (float *)in, out, n);
}

void jdsp_set_post_gain_db(void *handle, double gain_db) {
    if (handle) JamesDSPSetPostGain((JamesDSPLib *)handle, gain_db);
}

void jdsp_destroy(void *handle) {
    if (!handle) return;
    JamesDSPFree((JamesDSPLib *)handle);
    free(handle);
}

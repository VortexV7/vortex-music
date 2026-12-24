# Local patches to vendored libjamesdsp

Spike (Dec 23, 2026): 85/87 C sources cross-compile for Windows with
MinGW-w64 GCC 13 as-is. The 2 failures, and fixes applied here:

1. `jdsp/Effects/eel2/cpthread.c` — conflicting types for
   `pthread_create` / `pthread_cond_timedwait` on Windows.
   Fix in `cpthread.h` (`_WIN32` branch): added `#include <time.h>`
   (complete `struct timespec`) and `const` on the `pthread_create`
   declaration to match the `.c` file. After this it compiles.
2. `PrintfStdOutExtension.c` — `redirected_printf` redefinition when
   compiled with `-Dprintf=redirected_printf` under MinGW.
   Fix in `build.rs`: compile this one file without that define.
   After this it compiles.

Result: 87/87 sources compile for Windows (MinGW). MSVC is still
unproven — GNU C-isms (`-std=gnu11`, `vasprintf`, pthread shim) make
MinGW the expected Windows toolchain for the `jdsp` feature.

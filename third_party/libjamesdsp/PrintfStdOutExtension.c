#include "PrintfStdOutExtension.h"
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>

/* Vortex Music MSVC port: vasprintf/asprintf are GNU-only. Rewritten
 * with vsnprintf (C99, works on MSVC/glibc/clang alike). */

static stdOutHandler _printfStdOutHandlerPtr = 0;
static void* _printfStdOutHandlerUserPtr = 0;

int redirected_printf(const char * format, ...) {
    va_list ap;
    va_start(ap, format);
    va_list ap2;
    va_copy(ap2, ap);
    int needed = vsnprintf(0, 0, format, ap);
    va_end(ap);
    if (needed < 0) {
        va_end(ap2);
        return needed;
    }
    char* outstr = (char*)malloc((size_t)needed + 1);
    if (!outstr) {
        va_end(ap2);
        return -1;
    }
    int result = vsnprintf(outstr, (size_t)needed + 1, format, ap2);
    va_end(ap2);
    if (_printfStdOutHandlerPtr != 0)
        _printfStdOutHandlerPtr(outstr, _printfStdOutHandlerUserPtr);
    free(outstr);
    return result;
}

void __android_log_print(int severity, const char* tag, const char* msg, ...) {
    (void)severity;
    char buf[1024];
    int result = snprintf(buf, sizeof(buf), "%s: %s", tag, msg);
    if (result > 0 && _printfStdOutHandlerPtr != 0)
        _printfStdOutHandlerPtr(buf, _printfStdOutHandlerUserPtr);
}

void setPrintfStdOutHandler(stdOutHandler funcPtr, void* userData)
{
    _printfStdOutHandlerPtr = funcPtr;
    _printfStdOutHandlerUserPtr = userData;
}

int isPrintfStdOutHandlerSet()
{
    return _printfStdOutHandlerPtr != 0;
}

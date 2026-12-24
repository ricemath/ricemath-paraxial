/* Own interoperability declarations for 64-bit Windows Excel only. No SDK header. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <windows.h> // IWYU pragma: export
#include <stddef.h>
#include <stdint.h>
#ifndef _WIN64
#error This XLL requires 64-bit Windows
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err, w;
        struct { XLOPER12 *lparray; int32_t rows, columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
/* The largest union arm is a counted single reference: 2 + 2 padding + 16
 * bytes, rounded to 24 by 8-byte union alignment. Type follows at 24;
 * its 4 bytes and final alignment padding give 32 bytes overall. */
_Static_assert(sizeof(XCHAR) == 2, "Excel characters are UTF-16");
_Static_assert(sizeof(XLOPER12) == 32, "Windows x64 Excel value size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Excel type offset");
enum { xltypeNum=1, xltypeStr=2, xltypeErr=16, xltypeNil=128, xlerrNA=42, xltypeMulti=64, xltypeInt=2048,
       xlerrValue=15, xlerrNum=36, xlretSuccess=0, xlSpecial=0x4000,
       xlFree=xlSpecial, xlCoerce=xlSpecial+2, xlGetName=xlSpecial+9, xlfRegister=149 };
#define TYPE_QQ "QQQ$"
#define TYPE_QQBBB "QQQBBB$"
#define TYPE_QBB "QQBB$"
#define TYPE_BB "QBB$"
typedef int (WINAPI *ExcelCallback)(int, int, XLOPER12 **, XLOPER12 *);
#endif

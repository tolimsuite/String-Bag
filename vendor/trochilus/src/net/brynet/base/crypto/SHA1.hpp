
#ifndef SHA1_H_A545E61D43E9404E8D736869AB3CBFE7
#define SHA1_H_A545E61D43E9404E8D736869AB3CBFE7

#if !defined(SHA1_UTILITY_FUNCTIONS) && !defined(SHA1_NO_UTILITY_FUNCTIONS)
#define SHA1_UTILITY_FUNCTIONS
#endif

#if !defined(SHA1_STL_FUNCTIONS) && !defined(SHA1_NO_STL_FUNCTIONS)
#define SHA1_STL_FUNCTIONS
#if !defined(SHA1_UTILITY_FUNCTIONS)
#error STL functions require SHA1_UTILITY_FUNCTIONS.
#endif
#endif

#include <limits.h>
#include <memory.h>

#ifdef SHA1_UTILITY_FUNCTIONS
#include <stdio.h>
#include <string.h>
#endif

#ifdef SHA1_STL_FUNCTIONS
#include <string>
#endif

#ifdef _MSC_VER
#include <stdlib.h>
#endif





#if !defined(SHA1_LITTLE_ENDIAN) && !defined(SHA1_BIG_ENDIAN)
#define SHA1_LITTLE_ENDIAN
#endif




#if !defined(SHA1_WIPE_VARIABLES) && !defined(SHA1_NO_WIPE_VARIABLES)
#define SHA1_WIPE_VARIABLES
#endif

#if defined(SHA1_HAS_TCHAR)
#include <tchar.h>
#else
#ifdef _MSC_VER
#include <tchar.h>
#else
#ifndef TCHAR
#define TCHAR char
#endif
#ifndef _T
#define _T(__x) (__x)
#define _tmain main
#define _tprintf printf
#define _getts gets
#define _tcslen strlen
#define _tfopen fopen
#define _tcscpy strcpy
#define _tcscat strcat
#define _sntprintf snprintf
#endif
#endif
#endif




#ifndef UINT_8
#ifdef _MSC_VER
#define UINT_8 unsigned __int8
#else
#define UINT_8 unsigned char
#endif
#endif

#ifndef UINT_32
#ifdef _MSC_VER
#define UINT_32 unsigned __int32
#else
#if (ULONG_MAX == 0xFFFFFFFFUL)
#define UINT_32 unsigned long
#else
#define UINT_32 unsigned int
#endif
#endif
#endif

#ifndef INT_64
#ifdef _MSC_VER
#define INT_64 __int64
#else
#define INT_64 long long
#endif
#endif

#ifndef UINT_64
#ifdef _MSC_VER
#define UINT_64 unsigned __int64
#else
#define UINT_64 unsigned long long
#endif
#endif




typedef union {
    UINT_8 c[64];
    UINT_32 l[16];
} SHA1_WORKSPACE_BLOCK;


#define SHA1_MAX_FILE_BUFFER (32 * 20 * 820)


#ifndef ROL32
#ifdef _MSC_VER
#define ROL32(p_val32, p_nBits) _rotl(p_val32, p_nBits)
#else
#define ROL32(p_val32, p_nBits) (((p_val32) << (p_nBits)) | ((p_val32) >> (32 - (p_nBits))))
#endif
#endif

#ifdef SHA1_LITTLE_ENDIAN
#define SHABLK0(i) (m_block->l[i] = \
                            (ROL32(m_block->l[i], 24) & 0xFF00FF00) | (ROL32(m_block->l[i], 8) & 0x00FF00FF))
#else
#define SHABLK0(i) (m_block->l[i])
#endif

#define SHABLK(i) (m_block->l[i & 15] = ROL32(m_block->l[(i + 13) & 15] ^                                                       \
                                                      m_block->l[(i + 8) & 15] ^ m_block->l[(i + 2) & 15] ^ m_block->l[i & 15], \
                                              1))


#define S_R0(v, w, x, y, z, i)                                            \
    {                                                                     \
        z += ((w & (x ^ y)) ^ y) + SHABLK0(i) + 0x5A827999 + ROL32(v, 5); \
        w = ROL32(w, 30);                                                 \
    }
#define S_R1(v, w, x, y, z, i)                                           \
    {                                                                    \
        z += ((w & (x ^ y)) ^ y) + SHABLK(i) + 0x5A827999 + ROL32(v, 5); \
        w = ROL32(w, 30);                                                \
    }
#define S_R2(v, w, x, y, z, i)                                   \
    {                                                            \
        z += (w ^ x ^ y) + SHABLK(i) + 0x6ED9EBA1 + ROL32(v, 5); \
        w = ROL32(w, 30);                                        \
    }
#define S_R3(v, w, x, y, z, i)                                                 \
    {                                                                          \
        z += (((w | x) & y) | (w & x)) + SHABLK(i) + 0x8F1BBCDC + ROL32(v, 5); \
        w = ROL32(w, 30);                                                      \
    }
#define S_R4(v, w, x, y, z, i)                                   \
    {                                                            \
        z += (w ^ x ^ y) + SHABLK(i) + 0xCA62C1D6 + ROL32(v, 5); \
        w = ROL32(w, 30);                                        \
    }


class CSHA1
{
public:
#ifdef SHA1_UTILITY_FUNCTIONS

    enum REPORT_TYPE
    {
        REPORT_HEX = 0,
        REPORT_DIGIT = 1,
        REPORT_HEX_SHORT = 2
    };
#endif


    CSHA1()
    {
        (void) m_reserved0;
        (void) m_reserved1;
        m_block = (SHA1_WORKSPACE_BLOCK*) m_workspace;

        Reset();
    }

#ifdef SHA1_WIPE_VARIABLES
    ~CSHA1()
    {
        Reset();
    }
#endif

    void Reset()
    {

        m_state[0] = 0x67452301;
        m_state[1] = 0xEFCDAB89;
        m_state[2] = 0x98BADCFE;
        m_state[3] = 0x10325476;
        m_state[4] = 0xC3D2E1F0;

        m_count[0] = 0;
        m_count[1] = 0;
    }


    void Update(const UINT_8* pbData, UINT_32 uLen)
    {
        UINT_32 j = ((m_count[0] >> 3) & 0x3F);

        if ((m_count[0] += (uLen << 3)) < (uLen << 3))
            ++m_count[1];

        m_count[1] += (uLen >> 29);

        UINT_32 i;
        if ((j + uLen) > 63)
        {
            i = 64 - j;
            memcpy(&m_buffer[j], pbData, i);
            Transform(m_state, m_buffer);

            for (; (i + 63) < uLen; i += 64)
                Transform(m_state, &pbData[i]);

            j = 0;
        }
        else
            i = 0;

        if ((uLen - i) != 0)
            memcpy(&m_buffer[j], &pbData[i], uLen - i);
    }

#ifdef SHA1_UTILITY_FUNCTIONS

    bool HashFile(const TCHAR* tszFileName)
    {
        if (tszFileName == NULL)
            return false;

        FILE* fpIn = _tfopen(tszFileName, _T("rb"));
        if (fpIn == NULL)
            return false;

        UINT_8* pbData = new UINT_8[SHA1_MAX_FILE_BUFFER];
        if (pbData == NULL)
        {
            fclose(fpIn);
            return false;
        }

        bool bSuccess = true;
        while (true)
        {
            const size_t uRead = fread(pbData, 1, SHA1_MAX_FILE_BUFFER, fpIn);

            if (uRead > 0)
                Update(pbData, static_cast<UINT_32>(uRead));

            if (uRead < SHA1_MAX_FILE_BUFFER)
            {
                if (feof(fpIn) == 0)
                    bSuccess = false;
                break;
            }
        }

        fclose(fpIn);
        delete[] pbData;
        return bSuccess;
    }
#endif


    void Final()
    {
        UINT_32 i;

        UINT_8 pbFinalCount[8];
        for (i = 0; i < 8; ++i)
            pbFinalCount[i] = static_cast<UINT_8>((m_count[((i >= 4) ? 0 : 1)] >>
                                                   ((3 - (i & 3)) * 8)) &
                                                  0xFF);

        Update((UINT_8*) "\200", 1);

        while ((m_count[0] & 504) != 448)
            Update((UINT_8*) "\0", 1);

        Update(pbFinalCount, 8);

        for (i = 0; i < 20; ++i)
            m_digest[i] = static_cast<UINT_8>((m_state[i >> 2] >> ((3 -
                                                                    (i & 3)) *
                                                                   8)) &
                                              0xFF);


#ifdef SHA1_WIPE_VARIABLES
        memset(m_buffer, 0, 64);
        memset(m_state, 0, 20);
        memset(m_count, 0, 8);
        memset(pbFinalCount, 0, 8);
        Transform(m_state, m_buffer);
#endif
    }

#ifdef SHA1_UTILITY_FUNCTIONS
    bool ReportHash(TCHAR* tszReport, REPORT_TYPE rtReportType = REPORT_HEX) const
    {
        if (tszReport == NULL)
            return false;

        TCHAR tszTemp[16];

        if ((rtReportType == REPORT_HEX) || (rtReportType == REPORT_HEX_SHORT))
        {
            _sntprintf(tszTemp, 15, _T("%02X"), m_digest[0]);
            _tcscpy(tszReport, tszTemp);

            const TCHAR* lpFmt = ((rtReportType == REPORT_HEX) ? _T(" %02X") : _T("%02X"));
            for (size_t i = 1; i < 20; ++i)
            {
                _sntprintf(tszTemp, 15, lpFmt, m_digest[i]);
                _tcscat(tszReport, tszTemp);
            }
        }
        else if (rtReportType == REPORT_DIGIT)
        {
            _sntprintf(tszTemp, 15, _T("%u"), m_digest[0]);
            _tcscpy(tszReport, tszTemp);

            for (size_t i = 1; i < 20; ++i)
            {
                _sntprintf(tszTemp, 15, _T(" %u"), m_digest[i]);
                _tcscat(tszReport, tszTemp);
            }
        }
        else
            return false;

        return true;
    }
#endif

#ifdef SHA1_STL_FUNCTIONS
    bool ReportHashStl(std::basic_string<TCHAR>& strOut, REPORT_TYPE rtReportType =
                                                                 REPORT_HEX) const
    {
        TCHAR tszOut[84];
        const bool bResult = ReportHash(tszOut, rtReportType);
        if (bResult)
            strOut = tszOut;
        return bResult;
    }
#endif


    bool GetHash(UINT_8* pbDest20) const
    {
        if (pbDest20 == NULL)
            return false;
        memcpy(pbDest20, m_digest, 20);
        return true;
    }

private:

    void Transform(UINT_32* pState, const UINT_8* pBuffer)
    {
        UINT_32 a = pState[0], b = pState[1], c = pState[2], d = pState[3], e = pState[4];

        memcpy(m_block, pBuffer, 64);


        S_R0(a, b, c, d, e, 0);
        S_R0(e, a, b, c, d, 1);
        S_R0(d, e, a, b, c, 2);
        S_R0(c, d, e, a, b, 3);
        S_R0(b, c, d, e, a, 4);
        S_R0(a, b, c, d, e, 5);
        S_R0(e, a, b, c, d, 6);
        S_R0(d, e, a, b, c, 7);
        S_R0(c, d, e, a, b, 8);
        S_R0(b, c, d, e, a, 9);
        S_R0(a, b, c, d, e, 10);
        S_R0(e, a, b, c, d, 11);
        S_R0(d, e, a, b, c, 12);
        S_R0(c, d, e, a, b, 13);
        S_R0(b, c, d, e, a, 14);
        S_R0(a, b, c, d, e, 15);
        S_R1(e, a, b, c, d, 16);
        S_R1(d, e, a, b, c, 17);
        S_R1(c, d, e, a, b, 18);
        S_R1(b, c, d, e, a, 19);
        S_R2(a, b, c, d, e, 20);
        S_R2(e, a, b, c, d, 21);
        S_R2(d, e, a, b, c, 22);
        S_R2(c, d, e, a, b, 23);
        S_R2(b, c, d, e, a, 24);
        S_R2(a, b, c, d, e, 25);
        S_R2(e, a, b, c, d, 26);
        S_R2(d, e, a, b, c, 27);
        S_R2(c, d, e, a, b, 28);
        S_R2(b, c, d, e, a, 29);
        S_R2(a, b, c, d, e, 30);
        S_R2(e, a, b, c, d, 31);
        S_R2(d, e, a, b, c, 32);
        S_R2(c, d, e, a, b, 33);
        S_R2(b, c, d, e, a, 34);
        S_R2(a, b, c, d, e, 35);
        S_R2(e, a, b, c, d, 36);
        S_R2(d, e, a, b, c, 37);
        S_R2(c, d, e, a, b, 38);
        S_R2(b, c, d, e, a, 39);
        S_R3(a, b, c, d, e, 40);
        S_R3(e, a, b, c, d, 41);
        S_R3(d, e, a, b, c, 42);
        S_R3(c, d, e, a, b, 43);
        S_R3(b, c, d, e, a, 44);
        S_R3(a, b, c, d, e, 45);
        S_R3(e, a, b, c, d, 46);
        S_R3(d, e, a, b, c, 47);
        S_R3(c, d, e, a, b, 48);
        S_R3(b, c, d, e, a, 49);
        S_R3(a, b, c, d, e, 50);
        S_R3(e, a, b, c, d, 51);
        S_R3(d, e, a, b, c, 52);
        S_R3(c, d, e, a, b, 53);
        S_R3(b, c, d, e, a, 54);
        S_R3(a, b, c, d, e, 55);
        S_R3(e, a, b, c, d, 56);
        S_R3(d, e, a, b, c, 57);
        S_R3(c, d, e, a, b, 58);
        S_R3(b, c, d, e, a, 59);
        S_R4(a, b, c, d, e, 60);
        S_R4(e, a, b, c, d, 61);
        S_R4(d, e, a, b, c, 62);
        S_R4(c, d, e, a, b, 63);
        S_R4(b, c, d, e, a, 64);
        S_R4(a, b, c, d, e, 65);
        S_R4(e, a, b, c, d, 66);
        S_R4(d, e, a, b, c, 67);
        S_R4(c, d, e, a, b, 68);
        S_R4(b, c, d, e, a, 69);
        S_R4(a, b, c, d, e, 70);
        S_R4(e, a, b, c, d, 71);
        S_R4(d, e, a, b, c, 72);
        S_R4(c, d, e, a, b, 73);
        S_R4(b, c, d, e, a, 74);
        S_R4(a, b, c, d, e, 75);
        S_R4(e, a, b, c, d, 76);
        S_R4(d, e, a, b, c, 77);
        S_R4(c, d, e, a, b, 78);
        S_R4(b, c, d, e, a, 79);


        pState[0] += a;
        pState[1] += b;
        pState[2] += c;
        pState[3] += d;
        pState[4] += e;


#ifdef SHA1_WIPE_VARIABLES
        a = b = c = d = e = 0;
#endif
    }


    UINT_32 m_state[5];
    UINT_32 m_count[2];
    UINT_32 m_reserved0[1];
    UINT_8 m_buffer[64];
    UINT_8 m_digest[20];
    UINT_32 m_reserved1[3];

    UINT_8 m_workspace[64];
    SHA1_WORKSPACE_BLOCK* m_block;
};

#endif

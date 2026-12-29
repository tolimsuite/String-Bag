#ifndef _TQUIC_DEF_H_
#define _TQUIC_DEF_H_

#if defined(WIN32) || defined(_WIN32) || defined(__WIN32__) || defined(__NT__)
#include <winsock2.h>
#include <ws2tcpip.h>
typedef SSIZE_T ssize_t;
struct iovec {
  void  *iov_base;
  size_t iov_len;
};
#else
#include <sys/socket.h>
#include <sys/types.h>
#endif

typedef enum http3_error {
    HTTP3_NO_ERROR = 0,


    HTTP3_ERR_DONE = -1,


    HTTP3_ERR_GENERAL_PROTOCOL_ERROR = -2,



    HTTP3_ERR_INTERNAL_ERROR = -3,



    HTTP3_ERR_STREAM_CREATION_ERROR = -4,


    HTTP3_ERR_CLOSED_CRITICAL_STREAM = -5,



    HTTP3_ERR_FRAME_UNEXPECTED = -6,



    HTTP3_ERR_FRAME_ERROR = -7,



    HTTP3_ERR_EXCESSIVE_LOAD = -8,



    HTTP3_ERR_ID_ERROR = -9,


    HTTP3_ERR_SETTINGS_ERROR = -10,


    HTTP3_ERR_MISSING_SETTINGS = -11,




    HTTP3_ERR_STREAM_BLOCKED = -13,



    HTTP3_ERR_REQUEST_REJECTED = -14,


    HTTP3_ERR_REQUEST_CANCELLED = -15,


    HTTP3_ERR_REQUEST_INCOMPLETE = -16,


    HTTP3_ERR_MESSAGE_ERROR = -17,



    HTTP3_ERR_CONNECT_ERROR = -18,



    HTTP3_ERR_VERSION_FALLBACK = -19,



    HTTP3_ERR_QPACK_DECOMPRESSION_FAILED = -20,



    HTTP3_ERR_QPACK_ENCODER_STREAM_ERROR = -21,



    HTTP3_ERR_QPACK_DECODER_STREAM_ERROR = -22,
} http3_error;

#endif

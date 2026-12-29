#ifndef http_parser_h
#define http_parser_h

#include <assert.h>
#include <ctype.h>
#include <limits.h>
#include <stddef.h>
#include <string.h>

#ifdef __cplusplus
extern "C" {
#endif

#define HTTP_PARSER_VERSION_MAJOR 2
#define HTTP_PARSER_VERSION_MINOR 9
#define HTTP_PARSER_VERSION_PATCH 2

#include <stddef.h>
#if defined(_WIN32) && !defined(__MINGW32__) && \
        (!defined(_MSC_VER) || _MSC_VER < 1600) && !defined(__WINE__)
#include <BaseTsd.h>
typedef __int8 int8_t;
typedef unsigned __int8 uint8_t;
typedef __int16 int16_t;
typedef unsigned __int16 uint16_t;
typedef __int32 int32_t;
typedef unsigned __int32 uint32_t;
typedef __int64 int64_t;
typedef unsigned __int64 uint64_t;
#else
#include <stdint.h>
#endif

#ifndef HTTP_PARSER_STRICT
#define HTTP_PARSER_STRICT 1
#endif

#ifndef HTTP_MAX_HEADER_SIZE
#define HTTP_MAX_HEADER_SIZE (80 * 1024)
#endif

typedef struct http_parser http_parser;
typedef struct http_parser_settings http_parser_settings;


typedef int (*http_data_cb)(http_parser *, const char *at, size_t length);
typedef int (*http_cb)(http_parser *);


#define HTTP_STATUS_MAP(XX)                                                   \
    XX(100, CONTINUE, Continue)                                               \
    XX(101, SWITCHING_PROTOCOLS, Switching Protocols)                         \
    XX(102, PROCESSING, Processing)                                           \
    XX(200, OK, OK)                                                           \
    XX(201, CREATED, Created)                                                 \
    XX(202, ACCEPTED, Accepted)                                               \
    XX(203, NON_AUTHORITATIVE_INFORMATION, Non - Authoritative Information)   \
    XX(204, NO_CONTENT, No Content)                                           \
    XX(205, RESET_CONTENT, Reset Content)                                     \
    XX(206, PARTIAL_CONTENT, Partial Content)                                 \
    XX(207, MULTI_STATUS, Multi - Status)                                     \
    XX(208, ALREADY_REPORTED, Already Reported)                               \
    XX(226, IM_USED, IM Used)                                                 \
    XX(300, MULTIPLE_CHOICES, Multiple Choices)                               \
    XX(301, MOVED_PERMANENTLY, Moved Permanently)                             \
    XX(302, FOUND, Found)                                                     \
    XX(303, SEE_OTHER, See Other)                                             \
    XX(304, NOT_MODIFIED, Not Modified)                                       \
    XX(305, USE_PROXY, Use Proxy)                                             \
    XX(307, TEMPORARY_REDIRECT, Temporary Redirect)                           \
    XX(308, PERMANENT_REDIRECT, Permanent Redirect)                           \
    XX(400, BAD_REQUEST, Bad Request)                                         \
    XX(401, UNAUTHORIZED, Unauthorized)                                       \
    XX(402, PAYMENT_REQUIRED, Payment Required)                               \
    XX(403, FORBIDDEN, Forbidden)                                             \
    XX(404, NOT_FOUND, Not Found)                                             \
    XX(405, METHOD_NOT_ALLOWED, Method Not Allowed)                           \
    XX(406, NOT_ACCEPTABLE, Not Acceptable)                                   \
    XX(407, PROXY_AUTHENTICATION_REQUIRED, Proxy Authentication Required)     \
    XX(408, REQUEST_TIMEOUT, Request Timeout)                                 \
    XX(409, CONFLICT, Conflict)                                               \
    XX(410, GONE, Gone)                                                       \
    XX(411, LENGTH_REQUIRED, Length Required)                                 \
    XX(412, PRECONDITION_FAILED, Precondition Failed)                         \
    XX(413, PAYLOAD_TOO_LARGE, Payload Too Large)                             \
    XX(414, URI_TOO_LONG, URI Too Long)                                       \
    XX(415, UNSUPPORTED_MEDIA_TYPE, Unsupported Media Type)                   \
    XX(416, RANGE_NOT_SATISFIABLE, Range Not Satisfiable)                     \
    XX(417, EXPECTATION_FAILED, Expectation Failed)                           \
    XX(421, MISDIRECTED_REQUEST, Misdirected Request)                         \
    XX(422, UNPROCESSABLE_ENTITY, Unprocessable Entity)                       \
    XX(423, LOCKED, Locked)                                                   \
    XX(424, FAILED_DEPENDENCY, Failed Dependency)                             \
    XX(426, UPGRADE_REQUIRED, Upgrade Required)                               \
    XX(428, PRECONDITION_REQUIRED, Precondition Required)                     \
    XX(429, TOO_MANY_REQUESTS, Too Many Requests)                             \
    XX(431, REQUEST_HEADER_FIELDS_TOO_LARGE, Request Header Fields Too Large) \
    XX(451, UNAVAILABLE_FOR_LEGAL_REASONS, Unavailable For Legal Reasons)     \
    XX(500, INTERNAL_SERVER_ERROR, Internal Server Error)                     \
    XX(501, NOT_IMPLEMENTED, Not Implemented)                                 \
    XX(502, BAD_GATEWAY, Bad Gateway)                                         \
    XX(503, SERVICE_UNAVAILABLE, Service Unavailable)                         \
    XX(504, GATEWAY_TIMEOUT, Gateway Timeout)                                 \
    XX(505, HTTP_VERSION_NOT_SUPPORTED, HTTP Version Not Supported)           \
    XX(506, VARIANT_ALSO_NEGOTIATES, Variant Also Negotiates)                 \
    XX(507, INSUFFICIENT_STORAGE, Insufficient Storage)                       \
    XX(508, LOOP_DETECTED, Loop Detected)                                     \
    XX(510, NOT_EXTENDED, Not Extended)                                       \
    XX(511, NETWORK_AUTHENTICATION_REQUIRED, Network Authentication Required)

enum http_status
{
#define XX(num, name, string) HTTP_STATUS_##name = num,
    HTTP_STATUS_MAP(XX)
#undef XX
};


#define HTTP_METHOD_MAP(XX)          \
    XX(0, DELETE, DELETE)            \
    XX(1, GET, GET)                  \
    XX(2, HEAD, HEAD)                \
    XX(3, POST, POST)                \
    XX(4, PUT, PUT)                  \
                   \
    XX(5, CONNECT, CONNECT)          \
    XX(6, OPTIONS, OPTIONS)          \
    XX(7, TRACE, TRACE)              \
                         \
    XX(8, COPY, COPY)                \
    XX(9, LOCK, LOCK)                \
    XX(10, MKCOL, MKCOL)             \
    XX(11, MOVE, MOVE)               \
    XX(12, PROPFIND, PROPFIND)       \
    XX(13, PROPPATCH, PROPPATCH)     \
    XX(14, SEARCH, SEARCH)           \
    XX(15, UNLOCK, UNLOCK)           \
    XX(16, BIND, BIND)               \
    XX(17, REBIND, REBIND)           \
    XX(18, UNBIND, UNBIND)           \
    XX(19, ACL, ACL)                 \
                     \
    XX(20, REPORT, REPORT)           \
    XX(21, MKACTIVITY, MKACTIVITY)   \
    XX(22, CHECKOUT, CHECKOUT)       \
    XX(23, MERGE, MERGE)             \
                           \
    XX(24, MSEARCH, M - SEARCH)      \
    XX(25, NOTIFY, NOTIFY)           \
    XX(26, SUBSCRIBE, SUBSCRIBE)     \
    XX(27, UNSUBSCRIBE, UNSUBSCRIBE) \
                       \
    XX(28, PATCH, PATCH)             \
    XX(29, PURGE, PURGE)             \
                         \
    XX(30, MKCALENDAR, MKCALENDAR)   \
     \
    XX(31, LINK, LINK)               \
    XX(32, UNLINK, UNLINK)           \
                        \
    XX(33, SOURCE, SOURCE)

enum http_method
{
#define XX(num, name, string) HTTP_##name = num,
    HTTP_METHOD_MAP(XX)
#undef XX
};


enum http_parser_type
{
    HTTP_REQUEST,
    HTTP_RESPONSE,
    HTTP_BOTH
};


enum flags
{
    F_CHUNKED = 1 << 0,
    F_CONNECTION_KEEP_ALIVE = 1 << 1,
    F_CONNECTION_CLOSE = 1 << 2,
    F_CONNECTION_UPGRADE = 1 << 3,
    F_TRAILING = 1 << 4,
    F_UPGRADE = 1 << 5,
    F_SKIPBODY = 1 << 6,
    F_CONTENTLENGTH = 1 << 7
};


#define HTTP_ERRNO_MAP(XX)                                              \
                                                          \
    XX(OK, "success")                                                   \
                                                                        \
                                           \
    XX(CB_message_begin, "the on_message_begin callback failed")        \
    XX(CB_url, "the on_url callback failed")                            \
    XX(CB_header_field, "the on_header_field callback failed")          \
    XX(CB_header_value, "the on_header_value callback failed")          \
    XX(CB_headers_complete, "the on_headers_complete callback failed")  \
    XX(CB_body, "the on_body callback failed")                          \
    XX(CB_message_complete, "the on_message_complete callback failed")  \
    XX(CB_status, "the on_status callback failed")                      \
    XX(CB_chunk_header, "the on_chunk_header callback failed")          \
    XX(CB_chunk_complete, "the on_chunk_complete callback failed")      \
                                                                        \
                                            \
    XX(INVALID_EOF_STATE, "stream ended at an unexpected time")         \
    XX(HEADER_OVERFLOW,                                                 \
       "too many header bytes seen; overflow detected")                 \
    XX(CLOSED_CONNECTION,                                               \
       "data received after completed connection: close message")       \
    XX(INVALID_VERSION, "invalid HTTP version")                         \
    XX(INVALID_STATUS, "invalid HTTP status code")                      \
    XX(INVALID_METHOD, "invalid HTTP method")                           \
    XX(INVALID_URL, "invalid URL")                                      \
    XX(INVALID_HOST, "invalid host")                                    \
    XX(INVALID_PORT, "invalid port")                                    \
    XX(INVALID_PATH, "invalid path")                                    \
    XX(INVALID_QUERY_STRING, "invalid query string")                    \
    XX(INVALID_FRAGMENT, "invalid fragment")                            \
    XX(LF_EXPECTED, "LF character expected")                            \
    XX(INVALID_HEADER_TOKEN, "invalid character in header")             \
    XX(INVALID_CONTENT_LENGTH,                                          \
       "invalid character in content-length header")                    \
    XX(UNEXPECTED_CONTENT_LENGTH,                                       \
       "unexpected content-length header")                              \
    XX(INVALID_CHUNK_SIZE,                                              \
       "invalid character in chunk size header")                        \
    XX(INVALID_CONSTANT, "invalid constant string")                     \
    XX(INVALID_INTERNAL_STATE, "encountered unexpected internal state") \
    XX(STRICT, "strict mode assertion failed")                          \
    XX(PAUSED, "parser is paused")                                      \
    XX(UNKNOWN, "an unknown error occurred")


#define HTTP_ERRNO_GEN(n, s) HPE_##n,
enum http_errno
{
    HTTP_ERRNO_MAP(HTTP_ERRNO_GEN)
};
#undef HTTP_ERRNO_GEN


#define HTTP_PARSER_ERRNO(p) ((enum http_errno)(p)->http_errno)


struct http_parser
{
    unsigned int type : 2;
    unsigned int flags : 8;
    unsigned int state : 7;
    unsigned int header_state : 7;
    unsigned int index : 7;
    unsigned int lenient_http_headers : 1;

    uint32_t nread;
    uint64_t content_length;

    unsigned short http_major;
    unsigned short http_minor;
    unsigned int status_code : 16;
    unsigned int method : 8;
    unsigned int http_errno : 7;

    unsigned int upgrade : 1;

    void *data;
};


struct http_parser_settings
{
    http_cb on_message_begin;
    http_data_cb on_url;
    http_data_cb on_status;
    http_data_cb on_header_field;
    http_data_cb on_header_value;
    http_cb on_headers_complete;
    http_data_cb on_body;
    http_cb on_message_complete;
    http_cb on_chunk_header;
    http_cb on_chunk_complete;
};


enum http_parser_url_fields
{
    UF_SCHEMA = 0,
    UF_HOST = 1,
    UF_PORT = 2,
    UF_PATH = 3,
    UF_QUERY = 4,
    UF_FRAGMENT = 5,
    UF_USERINFO = 6,
    UF_MAX = 7
};


struct http_parser_url
{
    uint16_t field_set;
    uint16_t port;

    struct
    {
        uint16_t off;
        uint16_t len;
    } field_data[UF_MAX];
};


static unsigned long http_parser_version(void);

static void http_parser_init(http_parser *parser, enum http_parser_type type);


static void http_parser_settings_init(http_parser_settings *settings);


static size_t http_parser_execute(http_parser *parser,
                                  const http_parser_settings *settings,
                                  const char *data,
                                  size_t len);


static int http_should_keep_alive(const http_parser *parser);

static const char *http_method_str(enum http_method m);

static const char *http_status_str(enum http_status s);

static const char *http_errno_name(enum http_errno err);

static const char *http_errno_description(enum http_errno err);

static void http_parser_url_init(struct http_parser_url *u);

static int http_parser_parse_url(const char *buf, size_t buflen,
                                 int is_connect,
                                 struct http_parser_url *u);

static void http_parser_pause(http_parser *parser, int paused);

static int http_body_is_final(const http_parser *parser);

static void http_parser_set_max_header_size(uint32_t size);

static uint32_t max_header_size = HTTP_MAX_HEADER_SIZE;

#ifndef ULLONG_MAX
#define ULLONG_MAX ((uint64_t) -1)
#endif

#ifndef MIN
#define MIN(a, b) ((a) < (b) ? (a) : (b))
#endif

#ifndef ARRAY_SIZE
#define ARRAY_SIZE(a) (sizeof(a) / sizeof((a)[0]))
#endif

#ifndef BIT_AT
#define BIT_AT(a, i)                                  \
    (!!((unsigned int) (a)[(unsigned int) (i) >> 3] & \
        (1 << ((unsigned int) (i) &7))))
#endif

#ifndef ELEM_AT
#define ELEM_AT(a, i, v) ((unsigned int) (i) < ARRAY_SIZE(a) ? (a)[(i)] : (v))
#endif

#define SET_ERRNO(e)              \
    do                            \
    {                             \
        parser->nread = nread;    \
        parser->http_errno = (e); \
    } while (0)

#define CURRENT_STATE() p_state
#define UPDATE_STATE(V) p_state = (enum state)(V);
#define RETURN(V)                        \
    do                                   \
    {                                    \
        parser->nread = nread;           \
        parser->state = CURRENT_STATE(); \
        return (V);                      \
    } while (0);
#define REEXECUTE() \
    goto reexecute;

#ifdef __GNUC__
#define LIKELY(X) __builtin_expect(!!(X), 1)
#define UNLIKELY(X) __builtin_expect(!!(X), 0)
#else
#define LIKELY(X) (X)
#define UNLIKELY(X) (X)
#endif

#define CALLBACK_NOTIFY_(FOR, ER)                                \
    do                                                           \
    {                                                            \
        assert(HTTP_PARSER_ERRNO(parser) == HPE_OK);             \
                                                                 \
        if (LIKELY(settings->on_##FOR))                          \
        {                                                        \
            parser->state = CURRENT_STATE();                     \
            if (UNLIKELY(0 != settings->on_##FOR(parser)))       \
            {                                                    \
                SET_ERRNO(HPE_CB_##FOR);                         \
            }                                                    \
            UPDATE_STATE(parser->state);                         \
                                                                 \
             \
            if (UNLIKELY(HTTP_PARSER_ERRNO(parser) != HPE_OK))   \
            {                                                    \
                return (ER);                                     \
            }                                                    \
        }                                                        \
    } while (0)

#define CALLBACK_NOTIFY(FOR) CALLBACK_NOTIFY_(FOR, p - data + 1)

#define CALLBACK_NOTIFY_NOADVANCE(FOR) CALLBACK_NOTIFY_(FOR, p - data)

#define CALLBACK_DATA_(FOR, LEN, ER)                                         \
    do                                                                       \
    {                                                                        \
        assert(HTTP_PARSER_ERRNO(parser) == HPE_OK);                         \
                                                                             \
        if (FOR##_mark)                                                      \
        {                                                                    \
            if (LIKELY(settings->on_##FOR))                                  \
            {                                                                \
                parser->state = CURRENT_STATE();                             \
                if (UNLIKELY(0 !=                                            \
                             settings->on_##FOR(parser, FOR##_mark, (LEN)))) \
                {                                                            \
                    SET_ERRNO(HPE_CB_##FOR);                                 \
                }                                                            \
                UPDATE_STATE(parser->state);                                 \
                                                                             \
                         \
                if (UNLIKELY(HTTP_PARSER_ERRNO(parser) != HPE_OK))           \
                {                                                            \
                    return (ER);                                             \
                }                                                            \
            }                                                                \
            FOR##_mark = NULL;                                               \
        }                                                                    \
    } while (0)

#define CALLBACK_DATA(FOR) \
    CALLBACK_DATA_(FOR, p - FOR##_mark, p - data + 1)

#define CALLBACK_DATA_NOADVANCE(FOR) \
    CALLBACK_DATA_(FOR, p - FOR##_mark, p - data)

#define MARK(FOR)           \
    do                      \
    {                       \
        if (!FOR##_mark)    \
        {                   \
            FOR##_mark = p; \
        }                   \
    } while (0)

#define COUNT_HEADER_SIZE(V)                   \
    do                                         \
    {                                          \
        nread += (uint32_t)(V);                \
        if (UNLIKELY(nread > max_header_size)) \
        {                                      \
            SET_ERRNO(HPE_HEADER_OVERFLOW);    \
            goto error;                        \
        }                                      \
    } while (0)

#define PROXY_CONNECTION "proxy-connection"
#define CONNECTION "connection"
#define CONTENT_LENGTH "content-length"
#define TRANSFER_ENCODING "transfer-encoding"
#define UPGRADE "upgrade"
#define CHUNKED "chunked"
#define KEEP_ALIVE "keep-alive"
#define CLOSE "close"

static const char *method_strings[] =
        {
#define XX(num, name, string) #string,
                HTTP_METHOD_MAP(XX)
#undef XX
};

static const char tokens[256] = {
        0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0,
        ' ', '!', 0, '#', '$', '%', '&', '\'',
        0, 0, '*', '+', 0, '-', '.', 0,
        '0', '1', '2', '3', '4', '5', '6', '7',
        '8', '9', 0, 0, 0, 0, 0, 0,
        0, 'a', 'b', 'c', 'd', 'e', 'f', 'g',
        'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o',
        'p', 'q', 'r', 's', 't', 'u', 'v', 'w',
        'x', 'y', 'z', 0, 0, 0, '^', '_',
        '`', 'a', 'b', 'c', 'd', 'e', 'f', 'g',
        'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o',
        'p', 'q', 'r', 's', 't', 'u', 'v', 'w',
        'x', 'y', 'z', 0, '|', 0, '~', 0};

static const int8_t unhex[256] =
        {-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, -1, -1, -1, -1, -1, -1, -1, 10, 11, 12, 13, 14, 15, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 10, 11, 12, 13, 14, 15, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1};

#if HTTP_PARSER_STRICT
#define T(v) 0
#else
#define T(v) v
#endif

static const uint8_t normal_url_char[32] = {
        0 | 0 | 0 | 0 | 0 | 0 | 0 | 0,
        0 | T(2) | 0 | 0 | T(16) | 0 | 0 | 0,
        0 | 0 | 0 | 0 | 0 | 0 | 0 | 0,
        0 | 0 | 0 | 0 | 0 | 0 | 0 | 0,
        0 | 2 | 4 | 0 | 16 | 32 | 64 | 128,
        1 | 2 | 4 | 8 | 16 | 32 | 64 | 128,
        1 | 2 | 4 | 8 | 16 | 32 | 64 | 128,
        1 | 2 | 4 | 8 | 16 | 32 | 64 | 0,
        1 | 2 | 4 | 8 | 16 | 32 | 64 | 128,
        1 | 2 | 4 | 8 | 16 | 32 | 64 | 128,
        1 | 2 | 4 | 8 | 16 | 32 | 64 | 128,
        1 | 2 | 4 | 8 | 16 | 32 | 64 | 128,
        1 | 2 | 4 | 8 | 16 | 32 | 64 | 128,
        1 | 2 | 4 | 8 | 16 | 32 | 64 | 128,
        1 | 2 | 4 | 8 | 16 | 32 | 64 | 128,
        1 | 2 | 4 | 8 | 16 | 32 | 64 | 0,
};

#undef T

enum state
{
    s_dead = 1

    ,
    s_start_req_or_res,
    s_res_or_resp_H,
    s_start_res,
    s_res_H,
    s_res_HT,
    s_res_HTT,
    s_res_HTTP,
    s_res_http_major,
    s_res_http_dot,
    s_res_http_minor,
    s_res_http_end,
    s_res_first_status_code,
    s_res_status_code,
    s_res_status_start,
    s_res_status,
    s_res_line_almost_done

    ,
    s_start_req

    ,
    s_req_method,
    s_req_spaces_before_url,
    s_req_schema,
    s_req_schema_slash,
    s_req_schema_slash_slash,
    s_req_server_start,
    s_req_server,
    s_req_server_with_at,
    s_req_path,
    s_req_query_string_start,
    s_req_query_string,
    s_req_fragment_start,
    s_req_fragment,
    s_req_http_start,
    s_req_http_H,
    s_req_http_HT,
    s_req_http_HTT,
    s_req_http_HTTP,
    s_req_http_I,
    s_req_http_IC,
    s_req_http_major,
    s_req_http_dot,
    s_req_http_minor,
    s_req_http_end,
    s_req_line_almost_done

    ,
    s_header_field_start,
    s_header_field,
    s_header_value_discard_ws,
    s_header_value_discard_ws_almost_done,
    s_header_value_discard_lws,
    s_header_value_start,
    s_header_value,
    s_header_value_lws

    ,
    s_header_almost_done

    ,
    s_chunk_size_start,
    s_chunk_size,
    s_chunk_parameters,
    s_chunk_size_almost_done

    ,
    s_headers_almost_done,
    s_headers_done

    ,
    s_chunk_data,
    s_chunk_data_almost_done,
    s_chunk_data_done

    ,
    s_body_identity,
    s_body_identity_eof

    ,
    s_message_done
};

#define PARSING_HEADER(state) (state <= s_headers_done)

enum header_states
{
    h_general = 0,
    h_C,
    h_CO,
    h_CON

    ,
    h_matching_connection,
    h_matching_proxy_connection,
    h_matching_content_length,
    h_matching_transfer_encoding,
    h_matching_upgrade

    ,
    h_connection,
    h_content_length,
    h_content_length_num,
    h_content_length_ws,
    h_transfer_encoding,
    h_upgrade

    ,
    h_matching_transfer_encoding_chunked,
    h_matching_connection_token_start,
    h_matching_connection_keep_alive,
    h_matching_connection_close,
    h_matching_connection_upgrade,
    h_matching_connection_token

    ,
    h_transfer_encoding_chunked,
    h_connection_keep_alive,
    h_connection_close,
    h_connection_upgrade
};

enum http_host_state
{
    s_http_host_dead = 1,
    s_http_userinfo_start,
    s_http_userinfo,
    s_http_host_start,
    s_http_host_v6_start,
    s_http_host,
    s_http_host_v6,
    s_http_host_v6_end,
    s_http_host_v6_zone_start,
    s_http_host_v6_zone,
    s_http_host_port_start,
    s_http_host_port
};

#define CR '\r'
#define LF '\n'
#define LOWER(c) (unsigned char) (c | 0x20)
#define IS_ALPHA(c) (LOWER(c) >= 'a' && LOWER(c) <= 'z')
#define IS_NUM(c) ((c) >= '0' && (c) <= '9')
#define IS_ALPHANUM(c) (IS_ALPHA(c) || IS_NUM(c))
#define IS_HEX(c) (IS_NUM(c) || (LOWER(c) >= 'a' && LOWER(c) <= 'f'))
#define IS_MARK(c) ((c) == '-' || (c) == '_' || (c) == '.' ||                              \
                    (c) == '!' || (c) == '~' || (c) == '*' || (c) == '\'' || (c) == '(' || \
                    (c) == ')')
#define IS_USERINFO_CHAR(c) (IS_ALPHANUM(c) || IS_MARK(c) || (c) == '%' ||                         \
                             (c) == ';' || (c) == ':' || (c) == '&' || (c) == '=' || (c) == '+' || \
                             (c) == '$' || (c) == ',')

#define STRICT_TOKEN(c) ((c == ' ') ? 0 : tokens[(unsigned char) c])

#if HTTP_PARSER_STRICT
#define TOKEN(c) STRICT_TOKEN(c)
#define IS_URL_CHAR(c) (BIT_AT(normal_url_char, (unsigned char) c))
#define IS_HOST_CHAR(c) (IS_ALPHANUM(c) || (c) == '.' || (c) == '-')
#else
#define TOKEN(c) tokens[(unsigned char) c]
#define IS_URL_CHAR(c) \
    (BIT_AT(normal_url_char, (unsigned char) c) || ((c) &0x80))
#define IS_HOST_CHAR(c) \
    (IS_ALPHANUM(c) || (c) == '.' || (c) == '-' || (c) == '_')
#endif

#define IS_HEADER_CHAR(ch) \
    (ch == CR || ch == LF || ch == 9 || ((unsigned char) ch > 31 && ch != 127))

#define start_state (parser->type == HTTP_REQUEST ? s_start_req : s_start_res)

#if HTTP_PARSER_STRICT
#define STRICT_CHECK(cond)         \
    do                             \
    {                              \
        if (cond)                  \
        {                          \
            SET_ERRNO(HPE_STRICT); \
            goto error;            \
        }                          \
    } while (0)
#define NEW_MESSAGE() (http_should_keep_alive(parser) ? start_state : s_dead)
#else
#define STRICT_CHECK(cond)
#define NEW_MESSAGE() start_state
#endif

#define HTTP_STRERROR_GEN(n, s) {"HPE_" #n, s},
static struct
{
    const char *name;
    const char *description;
} http_strerror_tab[] = {
        HTTP_ERRNO_MAP(HTTP_STRERROR_GEN)};
#undef HTTP_STRERROR_GEN

static int http_message_needs_eof(const http_parser *parser);

static enum state
parse_url_char(enum state s, const char ch)
{
    if (ch == ' ' || ch == '\r' || ch == '\n')
    {
        return s_dead;
    }

#if HTTP_PARSER_STRICT
    if (ch == '\t' || ch == '\f')
    {
        return s_dead;
    }
#endif

    switch (s)
    {
        case s_req_spaces_before_url:
            if (ch == '/' || ch == '*')
            {
                return s_req_path;
            }

            if (IS_ALPHA(ch))
            {
                return s_req_schema;
            }

            break;

        case s_req_schema:
            if (IS_ALPHA(ch))
            {
                return s;
            }

            if (ch == ':')
            {
                return s_req_schema_slash;
            }

            break;

        case s_req_schema_slash:
            if (ch == '/')
            {
                return s_req_schema_slash_slash;
            }

            break;

        case s_req_schema_slash_slash:
            if (ch == '/')
            {
                return s_req_server_start;
            }

            break;

        case s_req_server_with_at:
            if (ch == '@')
            {
                return s_dead;
            }

        case s_req_server_start:
        case s_req_server:
            if (ch == '/')
            {
                return s_req_path;
            }

            if (ch == '?')
            {
                return s_req_query_string_start;
            }

            if (ch == '@')
            {
                return s_req_server_with_at;
            }

            if (IS_USERINFO_CHAR(ch) || ch == '[' || ch == ']')
            {
                return s_req_server;
            }

            break;

        case s_req_path:
            if (IS_URL_CHAR(ch))
            {
                return s;
            }

            switch (ch)
            {
                case '?':
                    return s_req_query_string_start;

                case '#':
                    return s_req_fragment_start;
            }

            break;

        case s_req_query_string_start:
        case s_req_query_string:
            if (IS_URL_CHAR(ch))
            {
                return s_req_query_string;
            }

            switch (ch)
            {
                case '?':
                    return s_req_query_string;

                case '#':
                    return s_req_fragment_start;
            }

            break;

        case s_req_fragment_start:
            if (IS_URL_CHAR(ch))
            {
                return s_req_fragment;
            }

            switch (ch)
            {
                case '?':
                    return s_req_fragment;

                case '#':
                    return s;
            }

            break;

        case s_req_fragment:
            if (IS_URL_CHAR(ch))
            {
                return s;
            }

            switch (ch)
            {
                case '?':
                case '#':
                    return s;
            }

            break;

        default:
            break;
    }

    return s_dead;
}

static size_t http_parser_execute(http_parser *parser,
                                  const http_parser_settings *settings,
                                  const char *data,
                                  size_t len)
{
    char c, ch;
    int8_t unhex_val;
    const char *p = data;
    const char *header_field_mark = 0;
    const char *header_value_mark = 0;
    const char *url_mark = 0;
    const char *body_mark = 0;
    const char *status_mark = 0;
    enum state p_state = (enum state) parser->state;
    const unsigned int lenient = parser->lenient_http_headers;
    uint32_t nread = parser->nread;

    if (HTTP_PARSER_ERRNO(parser) != HPE_OK)
    {
        return 0;
    }

    if (len == 0)
    {
        switch (CURRENT_STATE())
        {
            case s_body_identity_eof:
                CALLBACK_NOTIFY_NOADVANCE(message_complete);
                return 0;

            case s_dead:
            case s_start_req_or_res:
            case s_start_res:
            case s_start_req:
                return 0;

            default:
                SET_ERRNO(HPE_INVALID_EOF_STATE);
                return 1;
        }
    }

    if (CURRENT_STATE() == s_header_field)
        header_field_mark = data;
    if (CURRENT_STATE() == s_header_value)
        header_value_mark = data;
    switch (CURRENT_STATE())
    {
        case s_req_path:
        case s_req_schema:
        case s_req_schema_slash:
        case s_req_schema_slash_slash:
        case s_req_server_start:
        case s_req_server:
        case s_req_server_with_at:
        case s_req_query_string_start:
        case s_req_query_string:
        case s_req_fragment_start:
        case s_req_fragment:
            url_mark = data;
            break;
        case s_res_status:
            status_mark = data;
            break;
        default:
            break;
    }

    for (p = data; p != data + len; p++)
    {
        ch = *p;

        if (PARSING_HEADER(CURRENT_STATE()))
            COUNT_HEADER_SIZE(1);

    reexecute:
        switch (CURRENT_STATE())
        {

            case s_dead:
                if (LIKELY(ch == CR || ch == LF))
                    break;

                SET_ERRNO(HPE_CLOSED_CONNECTION);
                goto error;

            case s_start_req_or_res:
            {
                if (ch == CR || ch == LF)
                    break;
                parser->flags = 0;
                parser->content_length = ULLONG_MAX;

                if (ch == 'H')
                {
                    UPDATE_STATE(s_res_or_resp_H);

                    CALLBACK_NOTIFY(message_begin);
                }
                else
                {
                    parser->type = HTTP_REQUEST;
                    UPDATE_STATE(s_start_req);
                    REEXECUTE();
                }

                break;
            }

            case s_res_or_resp_H:
                if (ch == 'T')
                {
                    parser->type = HTTP_RESPONSE;
                    UPDATE_STATE(s_res_HT);
                }
                else
                {
                    if (UNLIKELY(ch != 'E'))
                    {
                        SET_ERRNO(HPE_INVALID_CONSTANT);
                        goto error;
                    }

                    parser->type = HTTP_REQUEST;
                    parser->method = HTTP_HEAD;
                    parser->index = 2;
                    UPDATE_STATE(s_req_method);
                }
                break;

            case s_start_res:
            {
                if (ch == CR || ch == LF)
                    break;
                parser->flags = 0;
                parser->content_length = ULLONG_MAX;

                if (ch == 'H')
                {
                    UPDATE_STATE(s_res_H);
                }
                else
                {
                    SET_ERRNO(HPE_INVALID_CONSTANT);
                    goto error;
                }

                CALLBACK_NOTIFY(message_begin);
                break;
            }

            case s_res_H:
                STRICT_CHECK(ch != 'T');
                UPDATE_STATE(s_res_HT);
                break;

            case s_res_HT:
                STRICT_CHECK(ch != 'T');
                UPDATE_STATE(s_res_HTT);
                break;

            case s_res_HTT:
                STRICT_CHECK(ch != 'P');
                UPDATE_STATE(s_res_HTTP);
                break;

            case s_res_HTTP:
                STRICT_CHECK(ch != '/');
                UPDATE_STATE(s_res_http_major);
                break;

            case s_res_http_major:
                if (UNLIKELY(!IS_NUM(ch)))
                {
                    SET_ERRNO(HPE_INVALID_VERSION);
                    goto error;
                }

                parser->http_major = ch - '0';
                UPDATE_STATE(s_res_http_dot);
                break;

            case s_res_http_dot:
            {
                if (UNLIKELY(ch != '.'))
                {
                    SET_ERRNO(HPE_INVALID_VERSION);
                    goto error;
                }

                UPDATE_STATE(s_res_http_minor);
                break;
            }

            case s_res_http_minor:
                if (UNLIKELY(!IS_NUM(ch)))
                {
                    SET_ERRNO(HPE_INVALID_VERSION);
                    goto error;
                }

                parser->http_minor = ch - '0';
                UPDATE_STATE(s_res_http_end);
                break;

            case s_res_http_end:
            {
                if (UNLIKELY(ch != ' '))
                {
                    SET_ERRNO(HPE_INVALID_VERSION);
                    goto error;
                }

                UPDATE_STATE(s_res_first_status_code);
                break;
            }

            case s_res_first_status_code:
            {
                if (!IS_NUM(ch))
                {
                    if (ch == ' ')
                    {
                        break;
                    }

                    SET_ERRNO(HPE_INVALID_STATUS);
                    goto error;
                }
                parser->status_code = ch - '0';
                UPDATE_STATE(s_res_status_code);
                break;
            }

            case s_res_status_code:
            {
                if (!IS_NUM(ch))
                {
                    switch (ch)
                    {
                        case ' ':
                            UPDATE_STATE(s_res_status_start);
                            break;
                        case CR:
                        case LF:
                            UPDATE_STATE(s_res_status_start);
                            REEXECUTE();
                            break;
                        default:
                            SET_ERRNO(HPE_INVALID_STATUS);
                            goto error;
                    }
                    break;
                }

                parser->status_code *= 10;
                parser->status_code += ch - '0';

                if (UNLIKELY(parser->status_code > 999))
                {
                    SET_ERRNO(HPE_INVALID_STATUS);
                    goto error;
                }

                break;
            }

            case s_res_status_start:
            {
                MARK(status);
                UPDATE_STATE(s_res_status);
                parser->index = 0;

                if (ch == CR || ch == LF)
                    REEXECUTE();

                break;
            }

            case s_res_status:
                if (ch == CR)
                {
                    UPDATE_STATE(s_res_line_almost_done);
                    CALLBACK_DATA(status);
                    break;
                }

                if (ch == LF)
                {
                    UPDATE_STATE(s_header_field_start);
                    CALLBACK_DATA(status);
                    break;
                }

                break;

            case s_res_line_almost_done:
                STRICT_CHECK(ch != LF);
                UPDATE_STATE(s_header_field_start);
                break;

            case s_start_req:
            {
                if (ch == CR || ch == LF)
                    break;
                parser->flags = 0;
                parser->content_length = ULLONG_MAX;

                if (UNLIKELY(!IS_ALPHA(ch)))
                {
                    SET_ERRNO(HPE_INVALID_METHOD);
                    goto error;
                }

                parser->method = (enum http_method) 0;
                parser->index = 1;
                switch (ch)
                {
                    case 'A':
                        parser->method = HTTP_ACL;
                        break;
                    case 'B':
                        parser->method = HTTP_BIND;
                        break;
                    case 'C':
                        parser->method = HTTP_CONNECT;
                        break;
                    case 'D':
                        parser->method = HTTP_DELETE;
                        break;
                    case 'G':
                        parser->method = HTTP_GET;
                        break;
                    case 'H':
                        parser->method = HTTP_HEAD;
                        break;
                    case 'L':
                        parser->method = HTTP_LOCK;
                        break;
                    case 'M':
                        parser->method = HTTP_MKCOL;
                        break;
                    case 'N':
                        parser->method = HTTP_NOTIFY;
                        break;
                    case 'O':
                        parser->method = HTTP_OPTIONS;
                        break;
                    case 'P':
                        parser->method = HTTP_POST;
                        break;
                    case 'R':
                        parser->method = HTTP_REPORT;
                        break;
                    case 'S':
                        parser->method = HTTP_SUBSCRIBE;
                        break;
                    case 'T':
                        parser->method = HTTP_TRACE;
                        break;
                    case 'U':
                        parser->method = HTTP_UNLOCK;
                        break;
                    default:
                        SET_ERRNO(HPE_INVALID_METHOD);
                        goto error;
                }
                UPDATE_STATE(s_req_method);

                CALLBACK_NOTIFY(message_begin);

                break;
            }

            case s_req_method:
            {
                const char *matcher;
                if (UNLIKELY(ch == '\0'))
                {
                    SET_ERRNO(HPE_INVALID_METHOD);
                    goto error;
                }

                matcher = method_strings[parser->method];
                if (ch == ' ' && matcher[parser->index] == '\0')
                {
                    UPDATE_STATE(s_req_spaces_before_url);
                }
                else if (ch == matcher[parser->index])
                {
                    ;
                }
                else if ((ch >= 'A' && ch <= 'Z') || ch == '-')
                {

                    switch (parser->method << 16 | parser->index << 8 | ch)
                    {
#define XX(meth, pos, ch, new_meth)           \
    case (HTTP_##meth << 16 | pos << 8 | ch): \
        parser->method = HTTP_##new_meth;     \
        break;

                        XX(POST, 1, 'U', PUT)
                        XX(POST, 1, 'A', PATCH)
                        XX(POST, 1, 'R', PROPFIND)
                        XX(PUT, 2, 'R', PURGE)
                        XX(CONNECT, 1, 'H', CHECKOUT)
                        XX(CONNECT, 2, 'P', COPY)
                        XX(MKCOL, 1, 'O', MOVE)
                        XX(MKCOL, 1, 'E', MERGE)
                        XX(MKCOL, 1, '-', MSEARCH)
                        XX(MKCOL, 2, 'A', MKACTIVITY)
                        XX(MKCOL, 3, 'A', MKCALENDAR)
                        XX(SUBSCRIBE, 1, 'E', SEARCH)
                        XX(SUBSCRIBE, 1, 'O', SOURCE)
                        XX(REPORT, 2, 'B', REBIND)
                        XX(PROPFIND, 4, 'P', PROPPATCH)
                        XX(LOCK, 1, 'I', LINK)
                        XX(UNLOCK, 2, 'S', UNSUBSCRIBE)
                        XX(UNLOCK, 2, 'B', UNBIND)
                        XX(UNLOCK, 3, 'I', UNLINK)
#undef XX
                        default:
                            SET_ERRNO(HPE_INVALID_METHOD);
                            goto error;
                    }
                }
                else
                {
                    SET_ERRNO(HPE_INVALID_METHOD);
                    goto error;
                }

                ++parser->index;
                break;
            }

            case s_req_spaces_before_url:
            {
                if (ch == ' ')
                    break;

                MARK(url);
                if (parser->method == HTTP_CONNECT)
                {
                    UPDATE_STATE(s_req_server_start);
                }

                UPDATE_STATE(parse_url_char(CURRENT_STATE(), ch));
                if (UNLIKELY(CURRENT_STATE() == s_dead))
                {
                    SET_ERRNO(HPE_INVALID_URL);
                    goto error;
                }

                break;
            }

            case s_req_schema:
            case s_req_schema_slash:
            case s_req_schema_slash_slash:
            case s_req_server_start:
            {
                switch (ch)
                {
                    case ' ':
                    case CR:
                    case LF:
                        SET_ERRNO(HPE_INVALID_URL);
                        goto error;
                    default:
                        UPDATE_STATE(parse_url_char(CURRENT_STATE(), ch));
                        if (UNLIKELY(CURRENT_STATE() == s_dead))
                        {
                            SET_ERRNO(HPE_INVALID_URL);
                            goto error;
                        }
                }

                break;
            }

            case s_req_server:
            case s_req_server_with_at:
            case s_req_path:
            case s_req_query_string_start:
            case s_req_query_string:
            case s_req_fragment_start:
            case s_req_fragment:
            {
                switch (ch)
                {
                    case ' ':
                        UPDATE_STATE(s_req_http_start);
                        CALLBACK_DATA(url);
                        break;
                    case CR:
                    case LF:
                        parser->http_major = 0;
                        parser->http_minor = 9;
                        UPDATE_STATE((ch == CR) ? s_req_line_almost_done : s_header_field_start);
                        CALLBACK_DATA(url);
                        break;
                    default:
                        UPDATE_STATE(parse_url_char(CURRENT_STATE(), ch));
                        if (UNLIKELY(CURRENT_STATE() == s_dead))
                        {
                            SET_ERRNO(HPE_INVALID_URL);
                            goto error;
                        }
                }
                break;
            }

            case s_req_http_start:
                switch (ch)
                {
                    case ' ':
                        break;
                    case 'H':
                        UPDATE_STATE(s_req_http_H);
                        break;
                    case 'I':
                        if (parser->method == HTTP_SOURCE)
                        {
                            UPDATE_STATE(s_req_http_I);
                            break;
                        }
                    default:
                        SET_ERRNO(HPE_INVALID_CONSTANT);
                        goto error;
                }
                break;

            case s_req_http_H:
                STRICT_CHECK(ch != 'T');
                UPDATE_STATE(s_req_http_HT);
                break;

            case s_req_http_HT:
                STRICT_CHECK(ch != 'T');
                UPDATE_STATE(s_req_http_HTT);
                break;

            case s_req_http_HTT:
                STRICT_CHECK(ch != 'P');
                UPDATE_STATE(s_req_http_HTTP);
                break;

            case s_req_http_I:
                STRICT_CHECK(ch != 'C');
                UPDATE_STATE(s_req_http_IC);
                break;

            case s_req_http_IC:
                STRICT_CHECK(ch != 'E');
                UPDATE_STATE(s_req_http_HTTP);
                break;

            case s_req_http_HTTP:
                STRICT_CHECK(ch != '/');
                UPDATE_STATE(s_req_http_major);
                break;

            case s_req_http_major:
                if (UNLIKELY(!IS_NUM(ch)))
                {
                    SET_ERRNO(HPE_INVALID_VERSION);
                    goto error;
                }

                parser->http_major = ch - '0';
                UPDATE_STATE(s_req_http_dot);
                break;

            case s_req_http_dot:
            {
                if (UNLIKELY(ch != '.'))
                {
                    SET_ERRNO(HPE_INVALID_VERSION);
                    goto error;
                }

                UPDATE_STATE(s_req_http_minor);
                break;
            }

            case s_req_http_minor:
                if (UNLIKELY(!IS_NUM(ch)))
                {
                    SET_ERRNO(HPE_INVALID_VERSION);
                    goto error;
                }

                parser->http_minor = ch - '0';
                UPDATE_STATE(s_req_http_end);
                break;

            case s_req_http_end:
            {
                if (ch == CR)
                {
                    UPDATE_STATE(s_req_line_almost_done);
                    break;
                }

                if (ch == LF)
                {
                    UPDATE_STATE(s_header_field_start);
                    break;
                }

                SET_ERRNO(HPE_INVALID_VERSION);
                goto error;
                break;
            }

            case s_req_line_almost_done:
            {
                if (UNLIKELY(ch != LF))
                {
                    SET_ERRNO(HPE_LF_EXPECTED);
                    goto error;
                }

                UPDATE_STATE(s_header_field_start);
                break;
            }

            case s_header_field_start:
            {
                if (ch == CR)
                {
                    UPDATE_STATE(s_headers_almost_done);
                    break;
                }

                if (ch == LF)
                {
                    UPDATE_STATE(s_headers_almost_done);
                    REEXECUTE();
                }

                c = TOKEN(ch);

                if (UNLIKELY(!c))
                {
                    SET_ERRNO(HPE_INVALID_HEADER_TOKEN);
                    goto error;
                }

                MARK(header_field);

                parser->index = 0;
                UPDATE_STATE(s_header_field);

                switch (c)
                {
                    case 'c':
                        parser->header_state = h_C;
                        break;

                    case 'p':
                        parser->header_state = h_matching_proxy_connection;
                        break;

                    case 't':
                        parser->header_state = h_matching_transfer_encoding;
                        break;

                    case 'u':
                        parser->header_state = h_matching_upgrade;
                        break;

                    default:
                        parser->header_state = h_general;
                        break;
                }
                break;
            }

            case s_header_field:
            {
                const char *start = p;
                for (; p != data + len; p++)
                {
                    ch = *p;
                    c = TOKEN(ch);

                    if (!c)
                        break;

                    switch (parser->header_state)
                    {
                        case h_general:
                        {
                            size_t left = data + len - p;
                            const char *pe = p + MIN(left, max_header_size);
                            while (p + 1 < pe && TOKEN(p[1]))
                            {
                                p++;
                            }
                            break;
                        }

                        case h_C:
                            parser->index++;
                            parser->header_state = (c == 'o' ? h_CO : h_general);
                            break;

                        case h_CO:
                            parser->index++;
                            parser->header_state = (c == 'n' ? h_CON : h_general);
                            break;

                        case h_CON:
                            parser->index++;
                            switch (c)
                            {
                                case 'n':
                                    parser->header_state = h_matching_connection;
                                    break;
                                case 't':
                                    parser->header_state = h_matching_content_length;
                                    break;
                                default:
                                    parser->header_state = h_general;
                                    break;
                            }
                            break;

                        case h_matching_connection:
                            parser->index++;
                            if (parser->index > sizeof(CONNECTION) - 1 || c != CONNECTION[parser->index])
                            {
                                parser->header_state = h_general;
                            }
                            else if (parser->index == sizeof(CONNECTION) - 2)
                            {
                                parser->header_state = h_connection;
                            }
                            break;

                        case h_matching_proxy_connection:
                            parser->index++;
                            if (parser->index > sizeof(PROXY_CONNECTION) - 1 || c != PROXY_CONNECTION[parser->index])
                            {
                                parser->header_state = h_general;
                            }
                            else if (parser->index == sizeof(PROXY_CONNECTION) - 2)
                            {
                                parser->header_state = h_connection;
                            }
                            break;

                        case h_matching_content_length:
                            parser->index++;
                            if (parser->index > sizeof(CONTENT_LENGTH) - 1 || c != CONTENT_LENGTH[parser->index])
                            {
                                parser->header_state = h_general;
                            }
                            else if (parser->index == sizeof(CONTENT_LENGTH) - 2)
                            {
                                parser->header_state = h_content_length;
                            }
                            break;

                        case h_matching_transfer_encoding:
                            parser->index++;
                            if (parser->index > sizeof(TRANSFER_ENCODING) - 1 || c != TRANSFER_ENCODING[parser->index])
                            {
                                parser->header_state = h_general;
                            }
                            else if (parser->index == sizeof(TRANSFER_ENCODING) - 2)
                            {
                                parser->header_state = h_transfer_encoding;
                            }
                            break;

                        case h_matching_upgrade:
                            parser->index++;
                            if (parser->index > sizeof(UPGRADE) - 1 || c != UPGRADE[parser->index])
                            {
                                parser->header_state = h_general;
                            }
                            else if (parser->index == sizeof(UPGRADE) - 2)
                            {
                                parser->header_state = h_upgrade;
                            }
                            break;

                        case h_connection:
                        case h_content_length:
                        case h_transfer_encoding:
                        case h_upgrade:
                            if (ch != ' ')
                                parser->header_state = h_general;
                            break;

                        default:
                            assert(0 && "Unknown header_state");
                            break;
                    }
                }

                if (p == data + len)
                {
                    --p;
                    COUNT_HEADER_SIZE(p - start);
                    break;
                }

                COUNT_HEADER_SIZE(p - start);

                if (ch == ':')
                {
                    UPDATE_STATE(s_header_value_discard_ws);
                    CALLBACK_DATA(header_field);
                    break;
                }

                SET_ERRNO(HPE_INVALID_HEADER_TOKEN);
                goto error;
            }

            case s_header_value_discard_ws:
                if (ch == ' ' || ch == '\t')
                    break;

                if (ch == CR)
                {
                    UPDATE_STATE(s_header_value_discard_ws_almost_done);
                    break;
                }

                if (ch == LF)
                {
                    UPDATE_STATE(s_header_value_discard_lws);
                    break;
                }

            case s_header_value_start:
            {
                MARK(header_value);

                UPDATE_STATE(s_header_value);
                parser->index = 0;

                c = LOWER(ch);

                switch (parser->header_state)
                {
                    case h_upgrade:
                        parser->flags |= F_UPGRADE;
                        parser->header_state = h_general;
                        break;

                    case h_transfer_encoding:
                        if ('c' == c)
                        {
                            parser->header_state = h_matching_transfer_encoding_chunked;
                        }
                        else
                        {
                            parser->header_state = h_general;
                        }
                        break;

                    case h_content_length:
                        if (UNLIKELY(!IS_NUM(ch)))
                        {
                            SET_ERRNO(HPE_INVALID_CONTENT_LENGTH);
                            goto error;
                        }

                        if (parser->flags & F_CONTENTLENGTH)
                        {
                            SET_ERRNO(HPE_UNEXPECTED_CONTENT_LENGTH);
                            goto error;
                        }

                        parser->flags |= F_CONTENTLENGTH;
                        parser->content_length = ch - '0';
                        parser->header_state = h_content_length_num;
                        break;

                    case h_content_length_ws:
                        break;

                    case h_connection:
                        if (c == 'k')
                        {
                            parser->header_state = h_matching_connection_keep_alive;
                        }
                        else if (c == 'c')
                        {
                            parser->header_state = h_matching_connection_close;
                        }
                        else if (c == 'u')
                        {
                            parser->header_state = h_matching_connection_upgrade;
                        }
                        else
                        {
                            parser->header_state = h_matching_connection_token;
                        }
                        break;

                    case h_matching_connection_token_start:
                        break;

                    default:
                        parser->header_state = h_general;
                        break;
                }
                break;
            }

            case s_header_value:
            {
                const char *start = p;
                enum header_states h_state = (enum header_states) parser->header_state;
                for (; p != data + len; p++)
                {
                    ch = *p;
                    if (ch == CR)
                    {
                        UPDATE_STATE(s_header_almost_done);
                        parser->header_state = h_state;
                        CALLBACK_DATA(header_value);
                        break;
                    }

                    if (ch == LF)
                    {
                        UPDATE_STATE(s_header_almost_done);
                        COUNT_HEADER_SIZE(p - start);
                        parser->header_state = h_state;
                        CALLBACK_DATA_NOADVANCE(header_value);
                        REEXECUTE();
                    }

                    if (!lenient && !IS_HEADER_CHAR(ch))
                    {
                        SET_ERRNO(HPE_INVALID_HEADER_TOKEN);
                        goto error;
                    }

                    c = LOWER(ch);

                    switch (h_state)
                    {
                        case h_general:
                        {
                            size_t left = data + len - p;
                            const char *pe = p + MIN(left, max_header_size);

                            for (; p != pe; p++)
                            {
                                ch = *p;
                                if (ch == CR || ch == LF)
                                {
                                    --p;
                                    break;
                                }
                                if (!lenient && !IS_HEADER_CHAR(ch))
                                {
                                    SET_ERRNO(HPE_INVALID_HEADER_TOKEN);
                                    goto error;
                                }
                            }
                            if (p == data + len)
                                --p;
                            break;
                        }

                        case h_connection:
                        case h_transfer_encoding:
                            assert(0 && "Shouldn't get here.");
                            break;

                        case h_content_length:
                            if (ch == ' ')
                                break;
                            h_state = h_content_length_num;
                        case h_content_length_num:
                        {
                            uint64_t t;

                            if (ch == ' ')
                            {
                                h_state = h_content_length_ws;
                                break;
                            }

                            if (UNLIKELY(!IS_NUM(ch)))
                            {
                                SET_ERRNO(HPE_INVALID_CONTENT_LENGTH);
                                parser->header_state = h_state;
                                goto error;
                            }

                            t = parser->content_length;
                            t *= 10;
                            t += ch - '0';

                            if (UNLIKELY((ULLONG_MAX - 10) / 10 < parser->content_length))
                            {
                                SET_ERRNO(HPE_INVALID_CONTENT_LENGTH);
                                parser->header_state = h_state;
                                goto error;
                            }

                            parser->content_length = t;
                            break;
                        }

                        case h_content_length_ws:
                            if (ch == ' ')
                                break;
                            SET_ERRNO(HPE_INVALID_CONTENT_LENGTH);
                            parser->header_state = h_state;
                            goto error;

                        case h_matching_transfer_encoding_chunked:
                            parser->index++;
                            if (parser->index > sizeof(CHUNKED) - 1 || c != CHUNKED[parser->index])
                            {
                                h_state = h_general;
                            }
                            else if (parser->index == sizeof(CHUNKED) - 2)
                            {
                                h_state = h_transfer_encoding_chunked;
                            }
                            break;

                        case h_matching_connection_token_start:
                            if (c == 'k')
                            {
                                h_state = h_matching_connection_keep_alive;
                            }
                            else if (c == 'c')
                            {
                                h_state = h_matching_connection_close;
                            }
                            else if (c == 'u')
                            {
                                h_state = h_matching_connection_upgrade;
                            }
                            else if (STRICT_TOKEN(c))
                            {
                                h_state = h_matching_connection_token;
                            }
                            else if (c == ' ' || c == '\t')
                            {
                            }
                            else
                            {
                                h_state = h_general;
                            }
                            break;

                        case h_matching_connection_keep_alive:
                            parser->index++;
                            if (parser->index > sizeof(KEEP_ALIVE) - 1 || c != KEEP_ALIVE[parser->index])
                            {
                                h_state = h_matching_connection_token;
                            }
                            else if (parser->index == sizeof(KEEP_ALIVE) - 2)
                            {
                                h_state = h_connection_keep_alive;
                            }
                            break;

                        case h_matching_connection_close:
                            parser->index++;
                            if (parser->index > sizeof(CLOSE) - 1 || c != CLOSE[parser->index])
                            {
                                h_state = h_matching_connection_token;
                            }
                            else if (parser->index == sizeof(CLOSE) - 2)
                            {
                                h_state = h_connection_close;
                            }
                            break;

                        case h_matching_connection_upgrade:
                            parser->index++;
                            if (parser->index > sizeof(UPGRADE) - 1 ||
                                c != UPGRADE[parser->index])
                            {
                                h_state = h_matching_connection_token;
                            }
                            else if (parser->index == sizeof(UPGRADE) - 2)
                            {
                                h_state = h_connection_upgrade;
                            }
                            break;

                        case h_matching_connection_token:
                            if (ch == ',')
                            {
                                h_state = h_matching_connection_token_start;
                                parser->index = 0;
                            }
                            break;

                        case h_transfer_encoding_chunked:
                            if (ch != ' ')
                                h_state = h_general;
                            break;

                        case h_connection_keep_alive:
                        case h_connection_close:
                        case h_connection_upgrade:
                            if (ch == ',')
                            {
                                if (h_state == h_connection_keep_alive)
                                {
                                    parser->flags |= F_CONNECTION_KEEP_ALIVE;
                                }
                                else if (h_state == h_connection_close)
                                {
                                    parser->flags |= F_CONNECTION_CLOSE;
                                }
                                else if (h_state == h_connection_upgrade)
                                {
                                    parser->flags |= F_CONNECTION_UPGRADE;
                                }
                                h_state = h_matching_connection_token_start;
                                parser->index = 0;
                            }
                            else if (ch != ' ')
                            {
                                h_state = h_matching_connection_token;
                            }
                            break;

                        default:
                            UPDATE_STATE(s_header_value);
                            h_state = h_general;
                            break;
                    }
                }
                parser->header_state = h_state;

                if (p == data + len)
                    --p;

                COUNT_HEADER_SIZE(p - start);
                break;
            }

            case s_header_almost_done:
            {
                if (UNLIKELY(ch != LF))
                {
                    SET_ERRNO(HPE_LF_EXPECTED);
                    goto error;
                }

                UPDATE_STATE(s_header_value_lws);
                break;
            }

            case s_header_value_lws:
            {
                if (ch == ' ' || ch == '\t')
                {
                    if (parser->header_state == h_content_length_num)
                    {
                        parser->header_state = h_content_length_ws;
                    }
                    UPDATE_STATE(s_header_value_start);
                    REEXECUTE();
                }

                switch (parser->header_state)
                {
                    case h_connection_keep_alive:
                        parser->flags |= F_CONNECTION_KEEP_ALIVE;
                        break;
                    case h_connection_close:
                        parser->flags |= F_CONNECTION_CLOSE;
                        break;
                    case h_transfer_encoding_chunked:
                        parser->flags |= F_CHUNKED;
                        break;
                    case h_connection_upgrade:
                        parser->flags |= F_CONNECTION_UPGRADE;
                        break;
                    default:
                        break;
                }

                UPDATE_STATE(s_header_field_start);
                REEXECUTE();
            }

            case s_header_value_discard_ws_almost_done:
            {
                STRICT_CHECK(ch != LF);
                UPDATE_STATE(s_header_value_discard_lws);
                break;
            }

            case s_header_value_discard_lws:
            {
                if (ch == ' ' || ch == '\t')
                {
                    UPDATE_STATE(s_header_value_discard_ws);
                    break;
                }
                else
                {
                    switch (parser->header_state)
                    {
                        case h_connection_keep_alive:
                            parser->flags |= F_CONNECTION_KEEP_ALIVE;
                            break;
                        case h_connection_close:
                            parser->flags |= F_CONNECTION_CLOSE;
                            break;
                        case h_connection_upgrade:
                            parser->flags |= F_CONNECTION_UPGRADE;
                            break;
                        case h_transfer_encoding_chunked:
                            parser->flags |= F_CHUNKED;
                            break;
                        case h_content_length:
                            SET_ERRNO(HPE_INVALID_CONTENT_LENGTH);
                            goto error;
                            break;
                        default:
                            break;
                    }

                    MARK(header_value);
                    UPDATE_STATE(s_header_field_start);
                    CALLBACK_DATA_NOADVANCE(header_value);
                    REEXECUTE();
                }
            }

            case s_headers_almost_done:
            {
                STRICT_CHECK(ch != LF);

                if (parser->flags & F_TRAILING)
                {
                    UPDATE_STATE(s_message_done);
                    CALLBACK_NOTIFY_NOADVANCE(chunk_complete);
                    REEXECUTE();
                }

                if ((parser->flags & F_CHUNKED) &&
                    (parser->flags & F_CONTENTLENGTH))
                {
                    SET_ERRNO(HPE_UNEXPECTED_CONTENT_LENGTH);
                    goto error;
                }

                UPDATE_STATE(s_headers_done);

                if ((parser->flags & F_UPGRADE) &&
                    (parser->flags & F_CONNECTION_UPGRADE))
                {
                    parser->upgrade =
                            (parser->type == HTTP_REQUEST || parser->status_code == 101);
                }
                else
                {
                    parser->upgrade = (parser->method == HTTP_CONNECT);
                }

                if (settings->on_headers_complete)
                {
                    switch (settings->on_headers_complete(parser))
                    {
                        case 0:
                            break;

                        case 2:
                            parser->upgrade = 1;

                        case 1:
                            parser->flags |= F_SKIPBODY;
                            break;

                        default:
                            SET_ERRNO(HPE_CB_headers_complete);
                            RETURN(p - data);
                    }
                }

                if (HTTP_PARSER_ERRNO(parser) != HPE_OK)
                {
                    RETURN(p - data);
                }

                REEXECUTE();
            }

            case s_headers_done:
            {
                int hasBody;
                STRICT_CHECK(ch != LF);

                parser->nread = 0;
                nread = 0;

                hasBody = parser->flags & F_CHUNKED ||
                          (parser->content_length > 0 && parser->content_length != ULLONG_MAX);
                if (parser->upgrade && (parser->method == HTTP_CONNECT ||
                                        (parser->flags & F_SKIPBODY) || !hasBody))
                {
                    UPDATE_STATE(NEW_MESSAGE());
                    CALLBACK_NOTIFY(message_complete);
                    RETURN((p - data) + 1);
                }

                if (parser->flags & F_SKIPBODY)
                {
                    UPDATE_STATE(NEW_MESSAGE());
                    CALLBACK_NOTIFY(message_complete);
                }
                else if (parser->flags & F_CHUNKED)
                {
                    UPDATE_STATE(s_chunk_size_start);
                }
                else
                {
                    if (parser->content_length == 0)
                    {
                        UPDATE_STATE(NEW_MESSAGE());
                        CALLBACK_NOTIFY(message_complete);
                    }
                    else if (parser->content_length != ULLONG_MAX)
                    {
                        UPDATE_STATE(s_body_identity);
                    }
                    else
                    {
                        if (!http_message_needs_eof(parser))
                        {
                            UPDATE_STATE(NEW_MESSAGE());
                            CALLBACK_NOTIFY(message_complete);
                        }
                        else
                        {
                            UPDATE_STATE(s_body_identity_eof);
                        }
                    }
                }

                break;
            }

            case s_body_identity:
            {
                uint64_t to_read = MIN(parser->content_length,
                                       (uint64_t)((data + len) - p));

                assert(parser->content_length != 0 && parser->content_length != ULLONG_MAX);

                MARK(body);
                parser->content_length -= to_read;
                p += to_read - 1;

                if (parser->content_length == 0)
                {
                    UPDATE_STATE(s_message_done);

                    CALLBACK_DATA_(body, p - body_mark + 1, p - data);
                    REEXECUTE();
                }

                break;
            }

            case s_body_identity_eof:
                MARK(body);
                p = data + len - 1;

                break;

            case s_message_done:
                UPDATE_STATE(NEW_MESSAGE());
                CALLBACK_NOTIFY(message_complete);
                if (parser->upgrade)
                {
                    RETURN((p - data) + 1);
                }
                break;

            case s_chunk_size_start:
            {
                assert(nread == 1);
                assert(parser->flags & F_CHUNKED);

                unhex_val = unhex[(unsigned char) ch];
                if (UNLIKELY(unhex_val == -1))
                {
                    SET_ERRNO(HPE_INVALID_CHUNK_SIZE);
                    goto error;
                }

                parser->content_length = unhex_val;
                UPDATE_STATE(s_chunk_size);
                break;
            }

            case s_chunk_size:
            {
                uint64_t t;

                assert(parser->flags & F_CHUNKED);

                if (ch == CR)
                {
                    UPDATE_STATE(s_chunk_size_almost_done);
                    break;
                }

                unhex_val = unhex[(unsigned char) ch];

                if (unhex_val == -1)
                {
                    if (ch == ';' || ch == ' ')
                    {
                        UPDATE_STATE(s_chunk_parameters);
                        break;
                    }

                    SET_ERRNO(HPE_INVALID_CHUNK_SIZE);
                    goto error;
                }

                t = parser->content_length;
                t *= 16;
                t += unhex_val;

                if (UNLIKELY((ULLONG_MAX - 16) / 16 < parser->content_length))
                {
                    SET_ERRNO(HPE_INVALID_CONTENT_LENGTH);
                    goto error;
                }

                parser->content_length = t;
                break;
            }

            case s_chunk_parameters:
            {
                assert(parser->flags & F_CHUNKED);
                if (ch == CR)
                {
                    UPDATE_STATE(s_chunk_size_almost_done);
                    break;
                }
                break;
            }

            case s_chunk_size_almost_done:
            {
                assert(parser->flags & F_CHUNKED);
                STRICT_CHECK(ch != LF);

                parser->nread = 0;
                nread = 0;

                if (parser->content_length == 0)
                {
                    parser->flags |= F_TRAILING;
                    UPDATE_STATE(s_header_field_start);
                }
                else
                {
                    UPDATE_STATE(s_chunk_data);
                }
                CALLBACK_NOTIFY(chunk_header);
                break;
            }

            case s_chunk_data:
            {
                uint64_t to_read = MIN(parser->content_length,
                                       (uint64_t)((data + len) - p));

                assert(parser->flags & F_CHUNKED);
                assert(parser->content_length != 0 && parser->content_length != ULLONG_MAX);

                MARK(body);
                parser->content_length -= to_read;
                p += to_read - 1;

                if (parser->content_length == 0)
                {
                    UPDATE_STATE(s_chunk_data_almost_done);
                }

                break;
            }

            case s_chunk_data_almost_done:
                assert(parser->flags & F_CHUNKED);
                assert(parser->content_length == 0);
                STRICT_CHECK(ch != CR);
                UPDATE_STATE(s_chunk_data_done);
                CALLBACK_DATA(body);
                break;

            case s_chunk_data_done:
                assert(parser->flags & F_CHUNKED);
                STRICT_CHECK(ch != LF);
                parser->nread = 0;
                nread = 0;
                UPDATE_STATE(s_chunk_size_start);
                CALLBACK_NOTIFY(chunk_complete);
                break;

            default:
                assert(0 && "unhandled state");
                SET_ERRNO(HPE_INVALID_INTERNAL_STATE);
                goto error;
        }
    }

    assert(((header_field_mark ? 1 : 0) +
            (header_value_mark ? 1 : 0) +
            (url_mark ? 1 : 0) +
            (body_mark ? 1 : 0) +
            (status_mark ? 1 : 0)) <= 1);

    CALLBACK_DATA_NOADVANCE(header_field);
    CALLBACK_DATA_NOADVANCE(header_value);
    CALLBACK_DATA_NOADVANCE(url);
    CALLBACK_DATA_NOADVANCE(body);
    CALLBACK_DATA_NOADVANCE(status);

    RETURN(len);

error:
    if (HTTP_PARSER_ERRNO(parser) == HPE_OK)
    {
        SET_ERRNO(HPE_UNKNOWN);
    }

    RETURN(p - data);
}

static int http_message_needs_eof(const http_parser *parser)
{
    if (parser->type == HTTP_REQUEST)
    {
        return 0;
    }

    if (parser->status_code / 100 == 1 ||
        parser->status_code == 204 ||
        parser->status_code == 304 ||
        parser->flags & F_SKIPBODY)
    {
        return 0;
    }

    if ((parser->flags & F_CHUNKED) || parser->content_length != ULLONG_MAX)
    {
        return 0;
    }

    return 1;
}

static int http_should_keep_alive(const http_parser *parser)
{
    if (parser->http_major > 0 && parser->http_minor > 0)
    {
        if (parser->flags & F_CONNECTION_CLOSE)
        {
            return 0;
        }
    }
    else
    {
        if (!(parser->flags & F_CONNECTION_KEEP_ALIVE))
        {
            return 0;
        }
    }

    return !http_message_needs_eof(parser);
}

static const char *
http_method_str(enum http_method m)
{
    return ELEM_AT(method_strings, m, "<unknown>");
}

static const char *
http_status_str(enum http_status s)
{
    switch (s)
    {
#define XX(num, name, string) \
    case HTTP_STATUS_##name:  \
        return #string;
        HTTP_STATUS_MAP(XX)
#undef XX
        default:
            return "<unknown>";
    }
}

static void
http_parser_init(http_parser *parser, enum http_parser_type t)
{
    void *data = parser->data;
    memset(parser, 0, sizeof(*parser));
    parser->data = data;
    parser->type = t;
    parser->state = (t == HTTP_REQUEST ? s_start_req : (t == HTTP_RESPONSE ? s_start_res : s_start_req_or_res));
    parser->http_errno = HPE_OK;
}

static void
http_parser_settings_init(http_parser_settings *settings)
{
    memset(settings, 0, sizeof(*settings));
}

static const char *
http_errno_name(enum http_errno err)
{
    assert(((size_t) err) < ARRAY_SIZE(http_strerror_tab));
    return http_strerror_tab[err].name;
}

static const char *
http_errno_description(enum http_errno err)
{
    assert(((size_t) err) < ARRAY_SIZE(http_strerror_tab));
    return http_strerror_tab[err].description;
}

static enum http_host_state
http_parse_host_char(enum http_host_state s, const char ch)
{
    switch (s)
    {
        case s_http_userinfo:
        case s_http_userinfo_start:
            if (ch == '@')
            {
                return s_http_host_start;
            }

            if (IS_USERINFO_CHAR(ch))
            {
                return s_http_userinfo;
            }
            break;

        case s_http_host_start:
            if (ch == '[')
            {
                return s_http_host_v6_start;
            }

            if (IS_HOST_CHAR(ch))
            {
                return s_http_host;
            }

            break;

        case s_http_host:
            if (IS_HOST_CHAR(ch))
            {
                return s_http_host;
            }

        case s_http_host_v6_end:
            if (ch == ':')
            {
                return s_http_host_port_start;
            }

            break;

        case s_http_host_v6:
            if (ch == ']')
            {
                return s_http_host_v6_end;
            }

        case s_http_host_v6_start:
            if (IS_HEX(ch) || ch == ':' || ch == '.')
            {
                return s_http_host_v6;
            }

            if (s == s_http_host_v6 && ch == '%')
            {
                return s_http_host_v6_zone_start;
            }
            break;

        case s_http_host_v6_zone:
            if (ch == ']')
            {
                return s_http_host_v6_end;
            }

        case s_http_host_v6_zone_start:
            if (IS_ALPHANUM(ch) || ch == '%' || ch == '.' || ch == '-' || ch == '_' ||
                ch == '~')
            {
                return s_http_host_v6_zone;
            }
            break;

        case s_http_host_port:
        case s_http_host_port_start:
            if (IS_NUM(ch))
            {
                return s_http_host_port;
            }

            break;

        default:
            break;
    }
    return s_http_host_dead;
}

static int
http_parse_host(const char *buf, struct http_parser_url *u, int found_at)
{
    enum http_host_state s;

    const char *p;
    size_t buflen = u->field_data[UF_HOST].off + u->field_data[UF_HOST].len;

    assert(u->field_set & (1 << UF_HOST));

    u->field_data[UF_HOST].len = 0;

    s = found_at ? s_http_userinfo_start : s_http_host_start;

    for (p = buf + u->field_data[UF_HOST].off; p < buf + buflen; p++)
    {
        enum http_host_state new_s = http_parse_host_char(s, *p);

        if (new_s == s_http_host_dead)
        {
            return 1;
        }

        switch (new_s)
        {
            case s_http_host:
                if (s != s_http_host)
                {
                    u->field_data[UF_HOST].off = (uint16_t)(p - buf);
                }
                u->field_data[UF_HOST].len++;
                break;

            case s_http_host_v6:
                if (s != s_http_host_v6)
                {
                    u->field_data[UF_HOST].off = (uint16_t)(p - buf);
                }
                u->field_data[UF_HOST].len++;
                break;

            case s_http_host_v6_zone_start:
            case s_http_host_v6_zone:
                u->field_data[UF_HOST].len++;
                break;

            case s_http_host_port:
                if (s != s_http_host_port)
                {
                    u->field_data[UF_PORT].off = (uint16_t)(p - buf);
                    u->field_data[UF_PORT].len = 0;
                    u->field_set |= (1 << UF_PORT);
                }
                u->field_data[UF_PORT].len++;
                break;

            case s_http_userinfo:
                if (s != s_http_userinfo)
                {
                    u->field_data[UF_USERINFO].off = (uint16_t)(p - buf);
                    u->field_data[UF_USERINFO].len = 0;
                    u->field_set |= (1 << UF_USERINFO);
                }
                u->field_data[UF_USERINFO].len++;
                break;

            default:
                break;
        }
        s = new_s;
    }

    switch (s)
    {
        case s_http_host_start:
        case s_http_host_v6_start:
        case s_http_host_v6:
        case s_http_host_v6_zone_start:
        case s_http_host_v6_zone:
        case s_http_host_port_start:
        case s_http_userinfo:
        case s_http_userinfo_start:
            return 1;
        default:
            break;
    }

    return 0;
}

static void
http_parser_url_init(struct http_parser_url *u)
{
    memset(u, 0, sizeof(*u));
}

static int http_parser_parse_url(const char *buf, size_t buflen, int is_connect,
                                 struct http_parser_url *u)
{
    enum state s;
    const char *p;
    enum http_parser_url_fields uf, old_uf;
    int found_at = 0;

    if (buflen == 0)
    {
        return 1;
    }

    u->port = u->field_set = 0;
    s = is_connect ? s_req_server_start : s_req_spaces_before_url;
    old_uf = UF_MAX;

    for (p = buf; p < buf + buflen; p++)
    {
        s = parse_url_char(s, *p);

        switch (s)
        {
            case s_dead:
                return 1;

            case s_req_schema_slash:
            case s_req_schema_slash_slash:
            case s_req_server_start:
            case s_req_query_string_start:
            case s_req_fragment_start:
                continue;

            case s_req_schema:
                uf = UF_SCHEMA;
                break;

            case s_req_server_with_at:
                found_at = 1;

            case s_req_server:
                uf = UF_HOST;
                break;

            case s_req_path:
                uf = UF_PATH;
                break;

            case s_req_query_string:
                uf = UF_QUERY;
                break;

            case s_req_fragment:
                uf = UF_FRAGMENT;
                break;

            default:
                assert(!"Unexpected state");
                return 1;
        }

        if (uf == old_uf)
        {
            u->field_data[uf].len++;
            continue;
        }

        u->field_data[uf].off = (uint16_t)(p - buf);
        u->field_data[uf].len = 1;

        u->field_set |= (1 << uf);
        old_uf = uf;
    }

    if ((u->field_set & (1 << UF_SCHEMA)) &&
        (u->field_set & (1 << UF_HOST)) == 0)
    {
        return 1;
    }

    if (u->field_set & (1 << UF_HOST))
    {
        if (http_parse_host(buf, u, found_at) != 0)
        {
            return 1;
        }
    }

    if (is_connect && u->field_set != ((1 << UF_HOST) | (1 << UF_PORT)))
    {
        return 1;
    }

    if (u->field_set & (1 << UF_PORT))
    {
        uint16_t off;
        uint16_t len;
        const char *p;
        const char *end;
        unsigned long v;

        off = u->field_data[UF_PORT].off;
        len = u->field_data[UF_PORT].len;
        end = buf + off + len;

        assert(off + len <= buflen && "Port number overflow");
        v = 0;
        for (p = buf + off; p < end; p++)
        {
            v *= 10;
            v += *p - '0';

            if (v > 0xffff)
            {
                return 1;
            }
        }

        u->port = (uint16_t) v;
    }

    return 0;
}

static void
http_parser_pause(http_parser *parser, int paused)
{
    if (HTTP_PARSER_ERRNO(parser) == HPE_OK ||
        HTTP_PARSER_ERRNO(parser) == HPE_PAUSED)
    {
        uint32_t nread = parser->nread;
        SET_ERRNO((paused) ? HPE_PAUSED : HPE_OK);
    }
    else
    {
        assert(0 && "Attempting to pause parser in error state");
    }
}

static int http_body_is_final(const struct http_parser *parser)
{
    return parser->state == s_message_done;
}

static unsigned long
http_parser_version(void)
{
    return HTTP_PARSER_VERSION_MAJOR * 0x10000 |
           HTTP_PARSER_VERSION_MINOR * 0x00100 |
           HTTP_PARSER_VERSION_PATCH * 0x00001;
}

static void
http_parser_set_max_header_size(uint32_t size)
{
    max_header_size = size;
}

#ifdef __cplusplus
}
#endif
#endif

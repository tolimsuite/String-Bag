#define SIZEOF_CERT_CHAIN_LIST_LENGTH 3

typedef struct QUIC_CREDENTIAL_CONFIG QUIC_CREDENTIAL_CONFIG;
typedef void QUIC_CERTIFICATE;

typedef struct QUIC_PORTABLE_CERTIFICATE {
    QUIC_CERTIFICATE* PlatformCertificate;
    QUIC_BUFFER PortableCertificate;
    QUIC_BUFFER PortableChain;
} QUIC_PORTABLE_CERTIFICATE;




QUIC_STATUS
CxPlatCertCreate(
    _In_ const QUIC_CREDENTIAL_CONFIG* CredConfig,
    _Out_ QUIC_CERTIFICATE** NewCertificate
    );




void
CxPlatCertFree(
    _In_ QUIC_CERTIFICATE* Certificate
    );





_Success_(return != FALSE)
BOOLEAN
CxPlatCertSelect(
    _In_opt_ QUIC_CERTIFICATE* Certificate,
    _In_reads_(SignatureAlgorithmsLength)
        const uint16_t *SignatureAlgorithms,
    _In_ size_t SignatureAlgorithmsLength,
    _Out_ uint16_t *SelectedSignature
    );





_Success_(return != NULL)
QUIC_CERTIFICATE*
CxPlatCertParseChain(
    _In_ size_t ChainBufferLength,
    _In_reads_(ChainBufferLength) const uint8_t *ChainBuffer
    );




_Success_(return != 0)
QUIC_STATUS
CxPlatGetPortableCertificate(
    _In_ QUIC_CERTIFICATE* Certificate,
    _Out_ QUIC_PORTABLE_CERTIFICATE* PortableCertificate
    );





_Success_(return != 0)
QUIC_STATUS
CxPlatGetPortableCertificateFromSerialized(
    _In_ QUIC_CERTIFICATE* SerializedCertificate,
    _Out_ QUIC_PORTABLE_CERTIFICATE* PortableCertificate
    );




void
CxPlatFreePortableCertificate(
    _In_ QUIC_PORTABLE_CERTIFICATE* PortableCertificate
    );





_Success_(return != 0)
size_t
CxPlatCertFormat(
    _In_opt_ QUIC_CERTIFICATE* Certificate,
    _In_ size_t BufferLength,
    _Out_writes_to_(BufferLength, return)
        uint8_t* Buffer
    );




_Success_(return != FALSE)
BOOLEAN
CxPlatCertValidateChain(
    _In_ const QUIC_CERTIFICATE* Certificate,
    _In_opt_z_ const char* Host,
    _In_ uint32_t CertFlags,
    _In_ uint32_t CredFlags,
    _Out_opt_ uint32_t* ValidationError
    );




_Success_(return != NULL)
void*
CxPlatCertGetPrivateKey(
    _In_ QUIC_CERTIFICATE* Certificate
    );




void
CxPlatCertDeletePrivateKey(
    _In_ void* PrivateKey
    );




_Success_(return != FALSE)
BOOLEAN
CxPlatCertVerify(
    _In_ QUIC_CERTIFICATE* Certificate,
    _In_ const uint16_t SignatureAlgorithm,
    _In_reads_(CertListToBeSignedLength)
        const uint8_t *CertListToBeSigned,
    _In_ size_t CertListToBeSignedLength,
    _In_reads_(SignatureLength)
        const uint8_t *Signature,
    _In_ size_t SignatureLength
    );

QUIC_STATUS
CxPlatCertExtractPrivateKey(
    _In_ const QUIC_CREDENTIAL_CONFIG* CredConfig,
    _In_z_ const char* Password,
    _Outptr_result_buffer_(*PfxSize) uint8_t** PfxBytes,
    _Out_ uint32_t* PfxSize
    );

_Success_(return != FALSE)
BOOLEAN
CxPlatCertVerifyRawCertificate(
    _In_reads_bytes_(X509CertLength) unsigned char* X509Cert,
    _In_ int X509CertLength,
    _In_opt_ const char* SNI,
    _In_ QUIC_CREDENTIAL_FLAGS CredFlags,
    _Out_opt_ uint32_t* PlatformVerificationError
    );

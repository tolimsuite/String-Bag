#pragma warning(disable:4100)
#pragma warning(disable:4189)
#pragma warning(disable:4200)
#pragma warning(disable:4201)
#pragma warning(disable:4204)
#pragma warning(disable:4214)
#pragma warning(disable:4324)
#pragma warning(disable:4746)

#pragma warning(disable:26035)
#pragma warning(disable:26451)
#pragma warning(disable:28931)

#define QUIC_API_ENABLE_INSECURE_FEATURES 1
#define QUIC_API_ENABLE_PREVIEW_FEATURES 1




#include "quic_platform.h"
#include "quic_datapath.h"
#include "quic_storage.h"
#include "quic_tls.h"
#include "quic_versions.h"
#include "quic_var_int.h"
#include "quic_trace.h"

#include "msquic.h"
#include "msquicp.h"

#define QUIC_VERSION_ONLY 1
#include "msquic.ver"




#include "quicdef.h"
#include "mtu_discovery.h"
#include "path.h"
#include "cid.h"
#include "transport_params.h"
#include "lookup.h"
#include "timer_wheel.h"
#include "settings.h"
#include "sent_packet_metadata.h"
#include "partition.h"
#include "library.h"
#include "operation.h"
#include "binding.h"
#include "api.h"
#include "registration.h"
#include "configuration.h"
#include "range.h"
#include "recv_buffer.h"
#include "send_buffer.h"
#include "frame.h"
#include "packet.h"
#include "worker.h"
#include "ack_tracker.h"
#include "packet_space.h"
#include "congestion_control.h"
#include "loss_detection.h"
#include "send.h"
#include "crypto.h"
#include "stream.h"
#include "stream_set.h"
#include "datagram.h"
#include "version_neg.h"
#include "connection.h"
#include "packet_builder.h"
#include "listener.h"
#include "cubic.h"
#include "bbr.h"
#include "sliding_window_extremum.h"

#include "trochilus.h"

#include <xtcp/xtcp.h>
#include <xtcp/core/stack.h>
#include <xtcp/ndi/manual.h>


#if defined(__clang__)
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wunused-function"
#elif defined(__GNUC__)
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wunused-function"
#endif
#include <brynet/Version.hpp>
#include <brynet/base/Packet.hpp>
#include <brynet/net/AsyncConnector.hpp>
#include <brynet/net/EventLoop.hpp>
#include <brynet/net/Socket.hpp>
#include <brynet/net/TcpConnection.hpp>
#include <brynet/net/TcpService.hpp>
#include <brynet/net/wrapper/ConnectionBuilder.hpp>
#include <brynet/net/wrapper/ServiceBuilder.hpp>
#if defined(__clang__)
#pragma clang diagnostic pop
#elif defined(__GNUC__)
#pragma GCC diagnostic pop
#endif

#include <algorithm>
#include <chrono>
#include <condition_variable>
#include <cstdint>
#include <cstring>
#include <exception>
#include <future>
#include <memory>
#include <mutex>
#include <string>
#include <thread>
#include <vector>

#include <arpa/inet.h>
#include <netinet/in.h>
#include <sys/socket.h>
#include <unistd.h>

#define TROCHILUS_VERSION_STRING "0.1.0"

namespace {

using brynet::base::BasePacketReader;
using brynet::net::AsyncConnector;
using brynet::net::EventLoop;
using brynet::net::IOThreadTcpService;
using brynet::net::TcpConnection;
using brynet::net::TcpSocket;
using brynet::net::wrapper::ConnectionBuilder;
using brynet::net::wrapper::ListenerBuilder;

constexpr auto kOverallTimeout = std::chrono::milliseconds(3000);
constexpr auto kConnectTimeout = std::chrono::milliseconds(2000);
constexpr auto kTeardownTimeout = std::chrono::milliseconds(500);
constexpr std::size_t kMinRecvBufferSize = 64 * 1024;
constexpr std::size_t kMaxRecvBufferSize = 64 * 1024 * 1024;
constexpr int kMaxBindAttempts = 8;

struct EchoState
{
    std::mutex mutex;
    std::condition_variable cv;

    const uint8_t* input = nullptr;
    std::size_t len = 0;
    uint8_t* out = nullptr;

    std::size_t received = 0;
    bool done = false;
    bool overflow = false;
    bool connect_failed = false;
    bool io_failed = false;
    bool client_closed = false;
    bool server_closed = false;

    TcpConnection::Ptr client_session;
    TcpConnection::Ptr server_session;
};



bool pick_loopback_port(uint16_t& port_out)
{
    const int fd = ::socket(AF_INET, SOCK_STREAM, 0);
    if (fd < 0)
    {
        return false;
    }

    sockaddr_in addr{};
    addr.sin_family = AF_INET;
    addr.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    addr.sin_port = 0;

    bool ok = false;
    if (::bind(fd, reinterpret_cast<const sockaddr*>(&addr), sizeof(addr)) == 0)
    {
        sockaddr_in bound{};
        socklen_t bound_len = sizeof(bound);
        if (::getsockname(fd, reinterpret_cast<sockaddr*>(&bound), &bound_len) == 0 &&
            bound_len >= sizeof(bound) && bound.sin_port != 0)
        {
            port_out = ntohs(bound.sin_port);
            ok = true;
        }
    }

    ::close(fd);
    return ok;
}


void flush_worker_loop(const EventLoop::Ptr& loop, std::chrono::milliseconds timeout)
{
    if (loop == nullptr)
    {
        return;
    }

    auto promise = std::make_shared<std::promise<void>>();
    auto future = promise->get_future();
    const std::weak_ptr<EventLoop> weak_loop = loop;

    try
    {
        loop->runAsyncFunctor([weak_loop, promise]() {
            if (auto locked = weak_loop.lock())
            {

                locked->runFunctorAfterLoop([promise]() {
                    try
                    {
                        promise->set_value();
                    }
                    catch (...)
                    {
                    }
                });
            }
        });
    }
    catch (...)
    {
        return;
    }

    (void) future.wait_for(timeout);
}

int loopback_echo_impl(const uint8_t* input,
                       std::size_t len,
                       uint8_t* out,
                       std::size_t out_cap,
                       std::size_t* out_len)
{
    (void) out_cap;

    EchoState state;
    state.input = input;
    state.len = len;
    state.out = out;

    const std::size_t recv_buffer_size =
            std::min<std::size_t>(std::max<std::size_t>(len, kMinRecvBufferSize),
                                  kMaxRecvBufferSize);

    auto service = IOThreadTcpService::Create();
    auto worker_loops = service->startWorkerThread(1);
    EventLoop::Ptr worker_loop = worker_loops.at(0);

    auto connector = AsyncConnector::Create();
    connector->startWorkerThread();


    auto on_server_enter = [&state](const TcpConnection::Ptr& session) {
        {
            std::lock_guard<std::mutex> lock(state.mutex);
            state.server_session = session;
        }

        session->setDataCallback([session](BasePacketReader& reader) {
            if (reader.size() > 0)
            {
                session->send(reader.begin(), reader.size());
            }
            reader.consumeAll();
        });

        session->setDisConnectCallback([&state](const TcpConnection::Ptr&) {
            {
                std::lock_guard<std::mutex> lock(state.mutex);
                state.server_closed = true;
            }
            state.cv.notify_all();
        });
    };

    ListenerBuilder listener;
    listener.WithService(service)
            .AddSocketProcess([](TcpSocket& socket) { socket.setNodelay(); })
            .WithMaxRecvBufferSize(recv_buffer_size)
            .AddEnterCallback(on_server_enter);

    uint16_t port = 0;
    bool listening = false;
    for (int attempt = 0; attempt < kMaxBindAttempts && !listening; ++attempt)
    {
        if (!pick_loopback_port(port))
        {
            break;
        }
        try
        {
            listener.WithAddr(false, "127.0.0.1", static_cast<std::size_t>(port)).asyncRun();
            listening = true;
        }
        catch (const std::exception&)
        {
            listening = false;
        }
    }
    if (!listening)
    {
        return TROCHILUS_ERR_INTERNAL;
    }


    auto on_client_enter = [&state](const TcpConnection::Ptr& session) {
        {
            std::lock_guard<std::mutex> lock(state.mutex);
            state.client_session = session;
        }

        session->setDataCallback([&state](BasePacketReader& reader) {
            const std::size_t n = reader.size();
            const char* data = reader.begin();
            bool notify = false;
            {
                std::lock_guard<std::mutex> lock(state.mutex);
                if (!state.done)
                {
                    if (n > state.len - state.received)
                    {
                        state.overflow = true;
                        state.done = true;
                        notify = true;
                    }
                    else
                    {
                        if (n > 0)
                        {
                            std::memcpy(state.out + state.received, data, n);
                            state.received += n;
                        }
                        if (state.received == state.len)
                        {
                            state.done = true;
                            notify = true;
                        }
                    }
                }
            }
            reader.consumeAll();
            if (notify)
            {
                state.cv.notify_all();
            }
        });

        session->setDisConnectCallback([&state](const TcpConnection::Ptr&) {
            {
                std::lock_guard<std::mutex> lock(state.mutex);
                state.client_closed = true;
                if (!state.done)
                {
                    state.io_failed = true;
                    state.done = true;
                }
            }
            state.cv.notify_all();
        });

        session->send(reinterpret_cast<const char*>(state.input), state.len);
    };

    auto on_connect_failed = [&state]() {
        {
            std::lock_guard<std::mutex> lock(state.mutex);
            state.connect_failed = true;
            state.done = true;
        }
        state.cv.notify_all();
    };

    const auto deadline = std::chrono::steady_clock::now() + kOverallTimeout;

    ConnectionBuilder connection;
    connection.WithService(service)
            .WithConnector(connector)
            .WithAddr("127.0.0.1", static_cast<std::size_t>(port))
            .WithTimeout(std::chrono::duration_cast<std::chrono::nanoseconds>(kConnectTimeout))
            .WithMaxRecvBufferSize(recv_buffer_size)
            .AddSocketProcessCallback([](TcpSocket& socket) { socket.setNodelay(); })
            .AddEnterCallback(on_client_enter)
            .WithFailedCallback(on_connect_failed);
    connection.asyncConnect();

    int result = TROCHILUS_OK;
    {
        std::unique_lock<std::mutex> lock(state.mutex);
        const bool finished = state.cv.wait_until(lock, deadline, [&state]() { return state.done; });
        if (!finished)
        {
            result = TROCHILUS_ERR_TIMEOUT;
        }
        else if (state.connect_failed)
        {
            result = TROCHILUS_ERR_CONNECT;
        }
        else if (state.overflow)
        {
            result = TROCHILUS_ERR_IO;
        }
        else if (state.io_failed)
        {
            result = TROCHILUS_ERR_IO;
        }
        else if (state.received != state.len)
        {
            result = TROCHILUS_ERR_INTERNAL;
        }
        else
        {
            result = TROCHILUS_OK;
        }
    }



    try
    {
        listener.stop();
    }
    catch (...)
    {
    }

    connector->stopWorkerThread();

    flush_worker_loop(worker_loop, kTeardownTimeout);

    TcpConnection::Ptr client_session;
    TcpConnection::Ptr server_session;
    {
        std::lock_guard<std::mutex> lock(state.mutex);
        client_session = state.client_session;
        server_session = state.server_session;
    }

    if (client_session != nullptr)
    {
        client_session->postDisConnect();
    }
    if (server_session != nullptr)
    {
        server_session->postDisConnect();
    }

    {
        std::unique_lock<std::mutex> lock(state.mutex);
        (void) state.cv.wait_for(lock, kTeardownTimeout, [&state, &client_session, &server_session]() {
            return (client_session == nullptr || state.client_closed) &&
                   (server_session == nullptr || state.server_closed);
        });
    }

    flush_worker_loop(worker_loop, kTeardownTimeout);

    client_session.reset();
    server_session.reset();
    {
        std::lock_guard<std::mutex> lock(state.mutex);
        state.client_session.reset();
        state.server_session.reset();
    }

    service->stopWorkerThread();

    if (result == TROCHILUS_OK)
    {
        *out_len = len;
    }
    return result;
}

std::string build_brynet_version()
{
    constexpr long version = BRYNET_VERSION;
    return std::to_string(version / 1000000) + "." +
           std::to_string((version / 1000) % 1000) + "." +
           std::to_string(version % 1000);
}

constexpr std::size_t kXtcpTestPayloadSize = 64;

void pump_manual_xtcp(xtcp::ndi::ManualBackend& from, xtcp::ndi::ManualBackend& to)
{
    uint8_t packet[65536];
    for (UInt32 guard = 0; guard < 1024 && from.TxPending() != 0; ++guard)
    {
        const UInt32 len = from.PollTx(packet);
        if (len == 0)
        {
            break;
        }
        to.Inject(packet, len, 0x0800);
    }
}

int xtcp_self_test_impl()
{
    static std::mutex mutex;
    std::lock_guard<std::mutex> lock(mutex);

    xtcp::buf::InitPools();

    int result = TROCHILUS_ERR_INTERNAL;
    {
        xtcp::ndi::ManualBackend backend_a;
        xtcp::ndi::ManualBackend backend_b;
        xtcp::XtcpStack stack_a(&backend_a);
        xtcp::XtcpStack stack_b(&backend_b);

        bool accepted = false;
        UInt64 server_conn = 0;
        stack_b.SetAcceptHandler([&accepted, &server_conn](UInt64 conn_id,
                                                          const xtcp::core::Endpoint&,
                                                          const xtcp::core::Endpoint&) {
            accepted = true;
            server_conn = conn_id;
            return true;
        });

        uint8_t received[kXtcpTestPayloadSize] = {};
        std::size_t received_len = 0;
        stack_b.SetRecvHandler([&received, &received_len](UInt64,
                                                          const Byte* data,
                                                          UInt32 len) {
            if (data == nullptr || received_len >= kXtcpTestPayloadSize)
            {
                return;
            }
            const std::size_t copy =
                    std::min<std::size_t>(len, kXtcpTestPayloadSize - received_len);
            std::memcpy(received + received_len, data, copy);
            received_len += copy;
        });

        xtcp::core::Endpoint local;
        local.family = 4;
        local.addr[0] = 0x0A000001u;
        local.port = 40000;
        xtcp::core::Endpoint remote;
        remote.family = 4;
        remote.addr[0] = 0x0A000002u;
        remote.port = 443;

        bool ok = stack_b.Listen(remote);
        const UInt64 conn = ok ? stack_a.Connect(local, remote) : 0;
        ok = ok && conn != 0;

        if (ok)
        {
            pump_manual_xtcp(backend_a, backend_b);
            pump_manual_xtcp(backend_b, backend_a);
            pump_manual_xtcp(backend_a, backend_b);
            ok = accepted && server_conn != 0 &&
                 stack_a.ConnectionState(conn) == xtcp::core::TcpState::kEstablished &&
                 stack_b.ConnectionState(server_conn) == xtcp::core::TcpState::kEstablished;
        }

        uint8_t payload[kXtcpTestPayloadSize];
        for (std::size_t i = 0; i < sizeof(payload); ++i)
        {
            payload[i] = static_cast<uint8_t>('a' + (i % 26));
        }

        bool sent = false;
        if (ok)
        {
            for (int i = 0; i < 200 && !sent; ++i)
            {
                sent = stack_a.Send(conn, payload, sizeof(payload));
                pump_manual_xtcp(backend_a, backend_b);
                pump_manual_xtcp(backend_b, backend_a);
                stack_a.PollAckTimers();
                stack_b.PollAckTimers();
                if (!sent)
                {
                    std::this_thread::sleep_for(std::chrono::milliseconds(1));
                }
            }
        }

        if (sent)
        {
            for (int i = 0; i < 200 && received_len < sizeof(payload); ++i)
            {
                pump_manual_xtcp(backend_a, backend_b);
                pump_manual_xtcp(backend_b, backend_a);
                stack_a.PollAckTimers();
                stack_b.PollAckTimers();
                std::this_thread::sleep_for(std::chrono::milliseconds(1));
            }
        }

        ok = ok && sent && received_len == sizeof(payload) &&
             std::memcmp(received, payload, sizeof(payload)) == 0;
        result = ok ? TROCHILUS_OK : TROCHILUS_ERR_INTERNAL;
    }

    xtcp::buf::ShutdownPools();
    return result;
}

}

extern "C" const char* trochilus_version(void)
{
    return TROCHILUS_VERSION_STRING;
}

extern "C" const char* trochilus_brynet_version(void)
{
    static const std::string version = build_brynet_version();
    return version.c_str();
}

extern "C" int trochilus_loopback_echo(const uint8_t* input,
                                       size_t len,
                                       uint8_t* out,
                                       size_t out_cap,
                                       size_t* out_len)
{
    if (out_len == nullptr)
    {
        return TROCHILUS_ERR_INVALID_ARG;
    }
    *out_len = 0;

    if (len == 0)
    {
        return TROCHILUS_OK;
    }
    if (input == nullptr || out == nullptr)
    {
        return TROCHILUS_ERR_INVALID_ARG;
    }
    if (out_cap < len)
    {
        return TROCHILUS_ERR_BUFFER_TOO_SMALL;
    }

    try
    {
        return loopback_echo_impl(input, len, out, out_cap, out_len);
    }
    catch (...)
    {
        return TROCHILUS_ERR_INTERNAL;
    }
}

extern "C" const char* trochilus_xtcp_version(void)
{
    return xtcp::Version();
}

extern "C" int trochilus_xtcp_self_test(void)
{
    try
    {
        return xtcp_self_test_impl();
    }
    catch (...)
    {
        return TROCHILUS_ERR_INTERNAL;
    }
}

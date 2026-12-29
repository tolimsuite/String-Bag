#pragma once

#include <xtcp/stdafx.h>

#include <functional>
#include <memory>
#include <mutex>
#include <string>
#include <unordered_map>

namespace xtcp {
    namespace plugin {
        struct ModuleVersion {
            UInt32 major = 1;
            UInt32 minor = 0;
            UInt32 patch = 0;

            bool CompatibleWith(const ModuleVersion& other) const noexcept {
                return major == other.major;
            }
        };

        struct ModuleInit {
            ModuleVersion version;
        };

        struct ProtocolStats {
            UInt64 events = 0;
            UInt64 errors = 0;
        };

        class IModuleContext {
        public:
            virtual ~IModuleContext() noexcept = default;
        };

        class IProtocolModule {
        public:
            virtual ~IProtocolModule() noexcept = default;
            virtual bool Probe(const ModuleVersion& framework) noexcept = 0;
            virtual IModuleContext* Create(const ModuleInit& init) noexcept = 0;
            virtual void Destroy(IModuleContext* context) noexcept = 0;
            virtual const ProtocolStats* GetStats() noexcept = 0;
        };

        typedef UInt64 ModuleId;

        class ModuleContextRef {
        public:
            ModuleContextRef() noexcept = default;
            virtual ~ModuleContextRef() noexcept;
            ModuleContextRef(const ModuleContextRef&) = delete;
            ModuleContextRef& operator=(const ModuleContextRef&) = delete;
            ModuleContextRef(ModuleContextRef&& other) noexcept;
            ModuleContextRef& operator=(ModuleContextRef&& other) noexcept;

            IModuleContext* Get() const noexcept { return context_; }
            bool IsValid() const noexcept { return NULLPTR != context_; }

        private:
            ModuleContextRef(ModuleId module, IModuleContext* context) noexcept;
            void Release() noexcept;

            ModuleId        module_  = 0;
            IModuleContext* context_ = NULLPTR;

            friend class PluginRegistry;
        };

        class PluginRegistry {
        public:
            static PluginRegistry& Instance() noexcept;

            ModuleId RegisterStatic(const char* name, IProtocolModule* module) noexcept;
            ModuleId Load(const char* path, const char* name = NULLPTR) noexcept;
            bool Unload(ModuleId id) noexcept;
            ModuleId Lookup(const char* name) const noexcept;
            ModuleContextRef CreateContext(ModuleId id) noexcept;

        private:
            struct Entry {
                std::string         name;
                IProtocolModule*    module     = NULLPTR;
                void*               handle     = NULLPTR;
                bool                dynamic    = false;
                bool                draining   = false;
                UInt64              refcount   = 0;
                ModuleId            id         = 0;
            };

            PluginRegistry() noexcept;
            ~PluginRegistry() noexcept;
            PluginRegistry(const PluginRegistry&) = delete;
            PluginRegistry& operator=(const PluginRegistry&) = delete;

            void ReleaseModule(Entry& entry) noexcept;

            mutable std::mutex                          syncobj_;
            std::unordered_map<ModuleId, Entry>         modules_;
            ModuleId                                    next_id_ = 1;

            friend class ModuleContextRef;
        };
    }
}

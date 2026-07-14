/*
 * Copyright (C) 2026 The Android Open Source Project
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 * http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

/*
 * UsbAoaService.h
 * Binder interface implementation for the aoa daemon.
 */

#pragma once

#include <android/hardware/usb/aoa/AccessoryMetadata.h>
#include <android/hardware/usb/aoa/AoaInitializationStatus.h>
#include <android/hardware/usb/aoa/AoaStreamOutputHandle.h>
#include <android/hardware/usb/aoa/BnUsbAoa.h>
#include <android/hardware/usb/aoa/IUsbAoaCallback.h>
#include <binder/BinderService.h>
#include <binder/Status.h>
#include <condition_variable>
#include <memory>
#include <mutex>
#include <queue>
#include <vector>
#include <string>
#include <thread>
#include <utils/String16.h>
#include <sys/vfs.h>
#include <linux/magic.h>
#ifndef FUNCTIONFS_MAGIC
#define FUNCTIONFS_MAGIC 0xa647361
#endif

#include "VendorControlRequestMonitor.h"
#include "AoaDescriptors.h"
#include "AccessoryLegacyBridgeThread.h"

using namespace android::hardware::usb::aoa;

namespace android {

    class UsbAoaService : public BinderService<UsbAoaService>, public BnUsbAoa {
    public:
        static char const* getServiceName() { return "aoad"; }
        AoaInitializationStatus mStatus;

        explicit UsbAoaService(std::unique_ptr<VendorControlRequestMonitor> monitor);
        ~UsbAoaService();

        // --- IUsbAoa AIDL Implementation ---

        binder::Status getAccessoryStrings(
                android::hardware::usb::aoa::AccessoryMetadata* _aidl_return) override;

        binder::Status isStartRequested(bool* _aidl_return) override;
        binder::Status getInitializationStatus(AoaInitializationStatus* _aidl_return) override;

        binder::Status openAccessory(::android::os::ParcelFileDescriptor* _aidl_return) override;
        binder::Status openAccessoryForInputStream(
                ::android::os::ParcelFileDescriptor* _aidl_return) override;
        binder::Status openAccessoryForOutputStream(
                ::android::os::ParcelFileDescriptor* _aidl_return) override;
        binder::Status getMaxPacketSize(int* _aidl_return) override;
        binder::Status openAccessoryForOutputStreamEncapsulated(
                ::android::hardware::usb::aoa::AoaStreamOutputHandle* _aidl_return) override;

        binder::Status setCallback(const sp<IUsbAoaCallback>& callback) override;

        // --- Core Implementation (for Rust reuse) ---
        int openAccessoryCore();
        int openAccessoryForInputStreamCore();
        int openAccessoryForOutputStreamCore();

        // Called by VendorControlRequestMonitor when it receives ACCESSORY_START, etc.
        void notifyStateChange(android::hardware::usb::aoa::AccessoryHandshakeState state);
        // Queues all state changes to be processed by the worker thread
        void queueStateChange(android::hardware::usb::aoa::AccessoryHandshakeState state);
        status_t dump(int fd, const Vector<String16>& args) override;

        // Called by VendorControlRequestMonitor when an error occurs during handshake.
        void notifyHandshakeError(int errorCode);

    private:
        std::mutex mLock;
        sp<IUsbAoaCallback> mCallback;
        std::unique_ptr<VendorControlRequestMonitor> mMonitor;

        /* This is set to a large placeholder value, its value is updated in
         * initializeSocketBufferSizeLimit() */
        int socket_buffer_size_limit = 100 * 1024 * 1024;

        std::mutex mAccessoryLegacyBridgeThreadMutex;

        std::unique_ptr<AccessoryLegacyBridgeThread> mAccessoryLegacyBridgeThread;
        // Protected by mQueueMutex
        std::queue<android::hardware::usb::aoa::AccessoryHandshakeState> mStateQueue;
        std::mutex mQueueMutex;
        std::condition_variable mQueueCv;
        std::thread mNotificationThread;
        // Protected by mQueueMutex
        bool mRunning;

        void initialize();
        void initializeSocketBufferSizeLimit();
        void setSocketBufferSize(int fd, int opt, int socketIdx, const std::string& optionName);
        bool checkAccessoryFfsDirectories();
        int openAccessoryControl();
        bool startVendorControlRequestMonitor();
        void notificationWorkerLoop();

        /** Constants */
        // Maximum number of pending state notifications before evicting oldest
        static constexpr size_t MAX_STATE_QUEUE_SIZE = 50;
         // padding for socket sndbuf to handle packet headers
        static constexpr int SOCKET_SNDBUF_SIZE_PADDING = 512;
    };

} // namespace android

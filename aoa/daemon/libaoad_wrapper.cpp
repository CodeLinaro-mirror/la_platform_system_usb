/*
 * Copyright (C) 2026 The Android Open Source Project
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *      http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

#define LOG_TAG "usbaoad_service_cxx"

#include "libaoad_wrapper.h"
#include "UsbAoaService.h"
#include <android/hardware/usb/aoa/BnUsbAoaCallback.h>
#include <utils/StrongPointer.h>
#include <android/binder_libbinder.h>
#include <android/binder_ibinder.h>
#include <android-base/logging.h>
#include <utils/String8.h>
#include <errno.h>

// Include the generated header to get definitions of shared structs
// and UsbAoaServiceWrapper mapping
#include "aoad_cxx_bridge.h"

using namespace android;
using namespace android::hardware::usb::aoa;

namespace android {

UsbAoaServiceWrapper::UsbAoaServiceWrapper() {
    auto monitor = std::make_unique<VendorControlRequestMonitor>();
    service = new UsbAoaService(std::move(monitor));
}

UsbAoaServiceWrapper::~UsbAoaServiceWrapper() {
    service->setCallback(nullptr);
}

void UsbAoaServiceWrapper::setCallback(AIBinder* callback_binder) const {
    if (callback_binder) {
        LOG(INFO) << "setCallback: Passing callback to service";
        sp<IBinder> platform_binder = AIBinder_toPlatformBinder(callback_binder);
        sp<IUsbAoaCallback> callback = interface_cast<IUsbAoaCallback>(platform_binder);
        service->setCallback(callback);
    } else {
        LOG(ERROR) << "setCallback: Null callback";
        service->setCallback(nullptr);
    }
}

AoadInitializationStatus UsbAoaServiceWrapper::getInitializationStatus() const {
    AoadInitializationStatus status{};
    status.is_ffs_directory_present = service->mStatus.isFfsDirectoryPresent;
    status.open_control_result = service->mStatus.openControlResult;
    status.disabled_by_user = service->mStatus.disabledByUser;
    return status;
}

bool UsbAoaServiceWrapper::getAccessoryMetadata(AoadAccessoryMetadata& metadata) const {
    AccessoryMetadata cppMetadata;
    auto status = service->getAccessoryStrings(&cppMetadata);
    if (!status.isOk()) {
        return false;
    }

    auto to_optional_string =
            [](const std::optional<android::String16>& str) -> OptionalString {
        OptionalString res;
        if (str.has_value()) {
            android::String8 str8(str.value());
            res.value = rust::String(str8.c_str());
            res.has_value = true;
        } else {
            res.value = rust::String("");
            res.has_value = false;
        }
        return res;
    };
    metadata.manufacturer = to_optional_string(cppMetadata.manufacturer);
    metadata.model = to_optional_string(cppMetadata.model);
    metadata.description = to_optional_string(cppMetadata.description);
    metadata.version = to_optional_string(cppMetadata.version);
    metadata.uri = to_optional_string(cppMetadata.uri);
    metadata.serial = to_optional_string(cppMetadata.serial);
    return true;

}

int UsbAoaServiceWrapper::openAccessoryCore() const {
    return service->openAccessoryCore();
}

int UsbAoaServiceWrapper::openAccessoryForInputStreamCore() const {
    return service->openAccessoryForInputStreamCore();
}

int UsbAoaServiceWrapper::openAccessoryForOutputStreamCore() const {
    return service->openAccessoryForOutputStreamCore();
}

int UsbAoaServiceWrapper::getMaxPacketSize() const {
    int maxPacketSize = -1;
    service->getMaxPacketSize(&maxPacketSize);
    return maxPacketSize;
}

bool UsbAoaServiceWrapper::isStartRequested() const {
    bool startRequested = false;
    service->isStartRequested(&startRequested);
    return startRequested;
}

std::unique_ptr<UsbAoaServiceWrapper> create_service() {
    return std::make_unique<UsbAoaServiceWrapper>();
}

} // namespace android

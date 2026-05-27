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

#pragma once

#include <utils/StrongPointer.h>
#include <memory>
#include "UsbAoaService.h"

struct AIBinder;

namespace android {

struct AoadInitializationStatus;
struct AoadAccessoryMetadata;

class UsbAoaServiceWrapper {
public:
    UsbAoaServiceWrapper();
    ~UsbAoaServiceWrapper();

    void setCallback(AIBinder* callback_binder) const;
    AoadInitializationStatus getInitializationStatus() const;
    bool getAccessoryMetadata(AoadAccessoryMetadata& metadata) const;
    int openAccessoryCore() const;
    int openAccessoryForInputStreamCore() const;
    int openAccessoryForOutputStreamCore() const;
    int getMaxPacketSize() const;
    bool isStartRequested() const;

private:
    sp<UsbAoaService> service;
};

std::unique_ptr<UsbAoaServiceWrapper> create_service();

} // namespace android

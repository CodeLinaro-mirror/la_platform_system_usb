// Copyright (C) 2026 The Android Open Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

#[cxx::bridge(namespace = "android")]
pub mod bridge {
    #[derive(Default)]
    struct OptionalString {
        value: String,
        has_value: bool,
    }

    #[derive(Default)]
    struct AoadAccessoryMetadata {
        manufacturer: OptionalString,
        model: OptionalString,
        description: OptionalString,
        version: OptionalString,
        uri: OptionalString,
        serial: OptionalString,
    }

    struct AoadInitializationStatus {
        is_ffs_directory_present: bool,
        open_control_result: i32,
        disabled_by_user: bool,
    }

    unsafe extern "C++" {
        include!("libaoad_wrapper.h");
        include!("android/binder_ibinder.h");

        type UsbAoaServiceWrapper;

        #[namespace = ""]
        type AIBinder;

        fn create_service() -> UniquePtr<UsbAoaServiceWrapper>;

        // Methods on UsbAoaServiceWrapper
        unsafe fn setCallback(self: &UsbAoaServiceWrapper, callback_binder: *mut AIBinder);
        fn getInitializationStatus(self: &UsbAoaServiceWrapper) -> AoadInitializationStatus;
        fn getAccessoryMetadata(
            self: &UsbAoaServiceWrapper,
            metadata: &mut AoadAccessoryMetadata,
        ) -> bool;
        fn openAccessoryCore(self: &UsbAoaServiceWrapper) -> i32;
        fn openAccessoryForInputStreamCore(self: &UsbAoaServiceWrapper) -> i32;
        fn openAccessoryForOutputStreamCore(self: &UsbAoaServiceWrapper) -> i32;
        fn getMaxPacketSize(self: &UsbAoaServiceWrapper) -> i32;
        fn isStartRequested(self: &UsbAoaServiceWrapper) -> bool;
    }
}

pub use bridge::*;

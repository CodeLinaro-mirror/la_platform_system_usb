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

//! This module implements the IUsbAoa AIDL interface

use android_hardware_usb_aoa::aidl::android::hardware::usb::aoa::{
    AccessoryMetadata::AccessoryMetadata, AoaInitializationStatus::AoaInitializationStatus,
    AoaStreamOutputHandle::AoaStreamOutputHandle, IUsbAoa::IUsbAoa,
    IUsbAoaCallback::IUsbAoaCallback,
};
use binder::{Interface, ParcelFileDescriptor, Result as BinderResult, Status, Strong};
use log::{debug, info};
use std::os::fd::{FromRawFd, OwnedFd};

mod ffi;
/// This struct is defined to implement IUsbAoa AIDL interface.
pub struct UsbAoaService {
    service_wrapper: cxx::UniquePtr<ffi::UsbAoaServiceWrapper>,
}

// Safety: UsbAoaService (C++) is thread-safe internally in C++ (uses mutexes)
unsafe impl Send for UsbAoaService {}

// Safety: UsbAoaService (C++) is thread-safe internally in C++ (uses mutexes)
unsafe impl Sync for UsbAoaService {}

impl UsbAoaService {
    /// Create a new instance of UsbAoaService
    pub fn new() -> Self {
        let service_wrapper = ffi::create_service();
        UsbAoaService { service_wrapper }
    }
}

impl Default for UsbAoaService {
    fn default() -> Self {
        Self::new()
    }
}

impl Interface for UsbAoaService {}

impl IUsbAoa for UsbAoaService {
    fn setCallback(&self, callback: &Strong<dyn IUsbAoaCallback>) -> BinderResult<()> {
        info!("setCallback called");
        use binder::unstable_api::AsNative;
        let mut binder = callback.as_binder();
        let raw_binder = binder.as_native_mut();
        // Safety: setCallback is safe to call with valid service_wrapper and raw_binder.
        unsafe {
            self.service_wrapper.setCallback(raw_binder as *mut ffi::AIBinder);
        }
        Ok(())
    }

    fn getInitializationStatus(&self) -> BinderResult<AoaInitializationStatus> {
        debug!("getInitializationStatus called");
        let c_status = self.service_wrapper.getInitializationStatus();
        Ok(AoaInitializationStatus {
            isFfsDirectoryPresent: c_status.is_ffs_directory_present,
            openControlResult: c_status.open_control_result,
            disabledByUser: c_status.disabled_by_user,
        })
    }

    fn getAccessoryStrings(&self) -> BinderResult<AccessoryMetadata> {
        debug!("getAccessoryStrings called");
        let mut c_metadata = ffi::AoadAccessoryMetadata::default();
        if self.service_wrapper.getAccessoryMetadata(&mut c_metadata) {
            let to_option = |opt: ffi::OptionalString| -> Option<String> {
                if opt.has_value { Some(opt.value) } else { None }
            };
            let metadata = AccessoryMetadata {
                manufacturer: to_option(c_metadata.manufacturer),
                model: to_option(c_metadata.model),
                description: to_option(c_metadata.description),
                version: to_option(c_metadata.version),
                uri: to_option(c_metadata.uri),
                serial: to_option(c_metadata.serial),
            };
            Ok(metadata)
        } else {
            Err(Status::from(binder::StatusCode::INVALID_OPERATION))
        }
    }

    fn openAccessory(&self) -> BinderResult<ParcelFileDescriptor> {
        debug!("openAccessory called");
        let fd = self.service_wrapper.openAccessoryCore();
        if fd < 0 {
            return Err(Status::new_service_specific_error(-fd, None));
        }
        // Safety: fd is a valid, open file descriptor returned by openAccessory.
        // We take ownership of it.
        unsafe {
            let owned_fd = OwnedFd::from_raw_fd(fd);
            Ok(ParcelFileDescriptor::new(owned_fd))
        }
    }

    fn openAccessoryForInputStream(&self) -> BinderResult<ParcelFileDescriptor> {
        debug!("openAccessoryForInputStream called");
        let fd = self.service_wrapper.openAccessoryForInputStreamCore();
        if fd < 0 {
            return Err(Status::new_service_specific_error(-fd, None));
        }
        // Safety: fd is a valid, open file descriptor returned by openAccessoryForInputStream.
        // We take ownership of it.
        unsafe {
            let owned_fd = OwnedFd::from_raw_fd(fd);
            Ok(ParcelFileDescriptor::new(owned_fd))
        }
    }

    fn openAccessoryForOutputStream(&self) -> BinderResult<ParcelFileDescriptor> {
        debug!("openAccessoryForOutputStream called");
        let fd = self.service_wrapper.openAccessoryForOutputStreamCore();
        if fd < 0 {
            return Err(Status::new_service_specific_error(-fd, None));
        }
        // Safety: fd is a valid, open file descriptor returned by openAccessoryForOutputStream.
        // We take ownership of it.
        unsafe {
            let owned_fd = OwnedFd::from_raw_fd(fd);
            Ok(ParcelFileDescriptor::new(owned_fd))
        }
    }

    fn openAccessoryForOutputStreamEncapsulated(&self) -> BinderResult<AoaStreamOutputHandle> {
        debug!("openAccessoryForOutputStreamEncapsulated called");
        let fd = self.service_wrapper.openAccessoryForOutputStreamCore();
        if fd < 0 {
            return Err(Status::new_service_specific_error(-fd, None));
        }

        let res = self.getMaxPacketSize()?;

        // Safety: fd is a valid, open file descriptor returned by openAccessoryForOutputStream.
        // We take ownership of it.
        unsafe {
            let owned_fd = OwnedFd::from_raw_fd(fd);
            let parcel_fd = ParcelFileDescriptor::new(owned_fd);

            Ok(AoaStreamOutputHandle { fd: Some(parcel_fd), maxPacketSize: res })
        }
    }

    fn getMaxPacketSize(&self) -> BinderResult<i32> {
        debug!("getMaxPacketSize called");
        let res = self.service_wrapper.getMaxPacketSize();
        if res < 0 { Err(Status::from(binder::StatusCode::INVALID_OPERATION)) } else { Ok(res) }
    }

    fn isStartRequested(&self) -> BinderResult<bool> {
        debug!("isStartRequested called");
        let res = self.service_wrapper.isStartRequested();
        Ok(res)
    }
}

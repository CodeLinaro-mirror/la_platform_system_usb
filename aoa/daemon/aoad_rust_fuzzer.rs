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

//! Fuzzer for IUsbAoa service.

#![no_main]

use android_hardware_usb_aoa::aidl::android::hardware::usb::aoa::IUsbAoa::BnUsbAoa;
use aoa_svc_rs::UsbAoaService;
use binder::BinderFeatures;
use binder_random_parcel_rs::fuzz_service;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let service = UsbAoaService::new();
    let service_binder = BnUsbAoa::new_binder(service, BinderFeatures::default());
    fuzz_service(&mut service_binder.as_binder(), data);
});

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

//! This implements the Rust based USB AOA Daemon.

use android_hardware_usb_aoa::aidl::android::hardware::usb::aoa::IUsbAoa::BnUsbAoa;
use aoa_svc_rs::UsbAoaService;
use binder::BinderFeatures;
use log::{LevelFilter, debug, error};

fn main() {
    let _init_success = logger::init(
        logger::Config::default().with_tag_on_device("aoad").with_max_level(LevelFilter::Trace),
    );
    debug!("rust aoa daemon starting up...");

    binder::ProcessState::start_thread_pool();

    let aoa_service = UsbAoaService::new();
    let my_service_binder = BnUsbAoa::new_binder(aoa_service, BinderFeatures::default());
    binder::add_service("aoad", my_service_binder.as_binder()).expect("Failed to register service");

    // Does not return - spawn or perform any work you mean to do before this call.
    binder::ProcessState::join_thread_pool();

    error!("Something went wrong! join_thread_pool returned.");
}

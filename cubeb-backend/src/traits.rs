// Copyright © 2017 Mozilla Foundation
//
// This program is made available under an ISC-style license.  See the
// accompanying file LICENSE for details.

use crate::ffi;
use cubeb_core::{
    DeviceId, DeviceInfo, DeviceRef, DeviceType, InputProcessingParams, Result, Stream,
    StreamParams, StreamParamsRef,
};
use std::ffi::CStr;
use std::os::raw::c_void;

/// A backend context. cubeb's C API may call these methods from any thread,
/// concurrently, and re-entrantly from backend callbacks, so they take
/// `&self` and implementors must be `Sync`.
pub trait ContextOps: Sync {
    fn init(context_name: Option<&CStr>) -> Result<Box<Self>>;
    fn backend_id(&self) -> &CStr;
    fn max_channel_count(&self) -> Result<u32>;
    fn min_latency(&self, params: StreamParams) -> Result<u32>;
    fn preferred_sample_rate(&self) -> Result<u32>;
    fn supported_input_processing_params(&self) -> Result<InputProcessingParams>;
    fn enumerate_devices(&self, devtype: DeviceType) -> Result<Box<[DeviceInfo]>>;
    fn device_collection_destroy(&self, collection: Box<[DeviceInfo]>) -> Result<()>;
    #[allow(clippy::too_many_arguments)]
    fn stream_init(
        &self,
        stream_name: Option<&CStr>,
        input_device: DeviceId,
        input_stream_params: Option<&StreamParamsRef>,
        output_device: DeviceId,
        output_stream_params: Option<&StreamParamsRef>,
        latency_frames: u32,
        data_callback: ffi::cubeb_data_callback,
        state_callback: ffi::cubeb_state_callback,
        user_ptr: *mut c_void,
    ) -> Result<Stream>;
    fn register_device_collection_changed(
        &self,
        devtype: DeviceType,
        cb: ffi::cubeb_device_collection_changed_callback,
        user_ptr: *mut c_void,
    ) -> Result<()>;
}

/// A backend stream. cubeb's C API may call these methods from any thread,
/// concurrently, and re-entrantly from the stream's callbacks, so they take
/// `&self` and implementors must be `Sync`.
pub trait StreamOps: Sync {
    fn start(&self) -> Result<()>;
    fn stop(&self) -> Result<()>;
    fn position(&self) -> Result<u64>;
    fn latency(&self) -> Result<u32>;
    fn input_latency(&self) -> Result<u32>;
    fn set_volume(&self, volume: f32) -> Result<()>;
    fn set_name(&self, name: &CStr) -> Result<()>;
    fn current_device(&self) -> Result<&DeviceRef>;
    fn set_input_mute(&self, mute: bool) -> Result<()>;
    fn set_input_processing_params(&self, params: InputProcessingParams) -> Result<()>;
    fn device_destroy(&self, device: &DeviceRef) -> Result<()>;
    fn register_device_changed_callback(
        &self,
        device_changed_callback: ffi::cubeb_device_changed_callback,
    ) -> Result<()>;
}

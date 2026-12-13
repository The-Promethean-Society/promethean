use promethean_net::NetworkFrame;

#[no_mangle]
pub extern "C" fn prom_validate_wire_frame(ptr: *const u8, len: usize) -> i32 {
    if ptr.is_null() || len == 0 || len > 8192 { return -1; }
    let bytes = unsafe { core::slice::from_raw_parts(ptr, len) };
    if NetworkFrame::decode(bytes).is_ok() { 1 } else { 0 }
}

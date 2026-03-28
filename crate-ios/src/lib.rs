extern "C" {
    fn js_promise_new() -> *mut u8;
    fn js_promise_resolve(promise: *mut u8, value: f64);
    fn js_nanbox_string(ptr: i64) -> f64;
    fn js_nanbox_pointer(ptr: i64) -> f64;
}

extern "C" {
    fn swift_appreview_request(
        callback: extern "C" fn(*mut u8, *const u8),
        context: *mut u8,
    );
}

extern "C" fn review_callback(context: *mut u8, result: *const u8) {
    unsafe {
        let promise = context;
        let val = js_nanbox_string(result as i64);
        js_promise_resolve(promise, val);
    }
}

#[no_mangle]
pub extern "C" fn sb_appreview_request() -> f64 {
    unsafe {
        let promise = js_promise_new();
        swift_appreview_request(review_callback, promise);
        js_nanbox_pointer(promise as i64)
    }
}

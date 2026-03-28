use jni::objects::{JObject, JValue};
use jni::JavaVM;

extern "C" {
    fn js_promise_new() -> *mut u8;
    fn js_promise_resolve(promise: *mut u8, value: f64);
    fn js_nanbox_string(ptr: i64) -> f64;
    fn js_nanbox_pointer(ptr: i64) -> f64;
}

fn resolve_promise(promise: *mut u8, json: &str) {
    unsafe {
        let c_str = std::ffi::CString::new(json).unwrap();
        let val = js_nanbox_string(c_str.as_ptr() as i64);
        std::mem::forget(c_str);
        js_promise_resolve(promise, val);
    }
}

fn get_java_vm() -> Result<JavaVM, String> {
    unsafe {
        let mut vm_ptr: *mut jni::sys::JavaVM = std::ptr::null_mut();
        let mut n_vms: jni::sys::jint = 0;
        let rc = jni::sys::JNI_GetCreatedJavaVMs(&mut vm_ptr, 1, &mut n_vms);
        if rc != 0 || n_vms == 0 || vm_ptr.is_null() {
            return Err("No JavaVM found".into());
        }
        JavaVM::from_raw(vm_ptr).map_err(|e| format!("Failed to wrap JavaVM: {}", e))
    }
}

/// Launches the Google Play In-App Review flow.
///
/// Requires `com.google.android.play:review` in the app's Gradle dependencies.
fn request_review_impl() -> Result<(), String> {
    let vm = get_java_vm()?;
    let mut env = vm
        .attach_current_thread_as_daemon()
        .map_err(|e| format!("Failed to attach JNI thread: {}", e))?;

    // Get the current Activity via PerryBridge.getActivity()
    let bridge_class = env
        .find_class("com/perry/app/PerryBridge")
        .map_err(|e| format!("PerryBridge not found: {}", e))?;
    let activity = env
        .call_static_method(
            bridge_class,
            "getActivity",
            "()Landroid/app/Activity;",
            &[],
        )
        .map_err(|e| format!("getActivity failed: {}", e))?
        .l()
        .map_err(|e| format!("getActivity returned wrong type: {}", e))?;

    // ReviewManagerFactory.create(activity)
    let factory_class = env
        .find_class("com/google/android/play/core/review/ReviewManagerFactory")
        .map_err(|_| {
            "Google Play In-App Review library not found. \
             Add implementation(\"com.google.android.play:review:2.0.2\") \
             to your app's build.gradle dependencies."
                .to_string()
        })?;
    let manager = env
        .call_static_method(
            factory_class,
            "create",
            "(Landroid/content/Context;)Lcom/google/android/play/core/review/ReviewManager;",
            &[JValue::Object(&activity)],
        )
        .map_err(|e| format!("ReviewManagerFactory.create failed: {}", e))?
        .l()
        .map_err(|e| format!("ReviewManagerFactory.create returned wrong type: {}", e))?;

    // manager.requestReviewFlow() -> Task<ReviewInfo>
    let request_task = env
        .call_method(
            &manager,
            "requestReviewFlow",
            "()Lcom/google/android/gms/tasks/Task;",
            &[],
        )
        .map_err(|e| format!("requestReviewFlow failed: {}", e))?
        .l()
        .map_err(|e| format!("requestReviewFlow returned wrong type: {}", e))?;

    // Tasks.await(task) -> ReviewInfo (blocks current thread)
    let tasks_class = env
        .find_class("com/google/android/gms/tasks/Tasks")
        .map_err(|e| format!("Tasks class not found: {}", e))?;
    let review_info = env
        .call_static_method(
            tasks_class,
            "await",
            "(Lcom/google/android/gms/tasks/Task;)Ljava/lang/Object;",
            &[JValue::Object(&request_task)],
        )
        .map_err(|e| format!("Failed to get ReviewInfo: {}", e))?
        .l()
        .map_err(|e| format!("Tasks.await returned wrong type: {}", e))?;

    // manager.launchReviewFlow(activity, reviewInfo) -> Task<Void>
    let launch_task = env
        .call_method(
            &manager,
            "launchReviewFlow",
            "(Landroid/app/Activity;Lcom/google/android/play/core/review/ReviewInfo;)Lcom/google/android/gms/tasks/Task;",
            &[JValue::Object(&activity), JValue::Object(&review_info)],
        )
        .map_err(|e| format!("launchReviewFlow failed: {}", e))?
        .l()
        .map_err(|e| format!("launchReviewFlow returned wrong type: {}", e))?;

    // Wait for the review flow to finish
    let _ = env.call_static_method(
        tasks_class,
        "await",
        "(Lcom/google/android/gms/tasks/Task;)Ljava/lang/Object;",
        &[JValue::Object(&launch_task)],
    );

    Ok(())
}

#[no_mangle]
pub extern "C" fn sb_appreview_request() -> f64 {
    unsafe {
        let promise = js_promise_new();
        let promise_addr = promise as usize;

        std::thread::spawn(move || {
            let promise = promise_addr as *mut u8;
            match request_review_impl() {
                Ok(()) => resolve_promise(promise, "{\"success\":true}"),
                Err(e) => {
                    let escaped = e.replace('\\', "\\\\").replace('"', "\\\"");
                    let json = format!("{{\"error\":\"{}\"}}", escaped);
                    resolve_promise(promise, &json);
                }
            }
        });

        js_nanbox_pointer(promise as i64)
    }
}

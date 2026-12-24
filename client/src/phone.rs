//! What the Android app asks of its activity (`MainActivity.java`): the vibration motor, and what
//! the camera's cutout takes from the screen. On the web the page answers instead (see
//! `ui/touch.rs` and `ui/safe_area.rs`).

use bevy::android::ANDROID_APP;
use jni::objects::{JObject, JValue};
use jni::{JNIEnv, JavaVM};

use crate::ui::safe_area::SafeArea;

/// Vibrates for this many milliseconds.
pub fn vibrate(milliseconds: u32) {
    with_activity(|env, activity| {
        let milliseconds = JValue::Int(milliseconds as i32);
        env.call_method(activity, "vibrate", "(I)V", &[milliseconds])?;
        Ok(())
    });
}

/// How far in from each edge the screen is whole, in logical pixels.
pub fn safe_area() -> Option<SafeArea> {
    with_activity(|env, activity| {
        let mut side = |index: i32| {
            env.call_method(activity, "safeInset", "(I)F", &[JValue::Int(index)])?
                .f()
        };
        Ok(SafeArea {
            top: side(0)?,
            right: side(1)?,
            bottom: side(2)?,
            left: side(3)?,
        })
    })
}

fn with_activity<T>(
    call: impl FnOnce(&mut JNIEnv, &JObject) -> jni::errors::Result<T>,
) -> Option<T> {
    let app = ANDROID_APP.get()?;
    // SAFETY: the activity's glue gives the process's Java VM, which lives as long as it does.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }.ok()?;
    let mut env = vm.attach_current_thread_permanently().ok()?;
    // SAFETY: a global reference the glue holds for as long as the app runs; dropping a `JObject`
    // releases nothing.
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
    let answer = call(&mut env, &activity);
    if answer.is_err() {
        let _ = env.exception_clear();
    }
    answer.ok()
}

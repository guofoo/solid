// The same conversion and posting used for a Studio HostRelay::FileDialog answer.
// The native test driver passes a filename for a fixture in its own fresh directory.
use makepad_widgets::makepad_platform::{hosted_relay, studio::RelayFileDialogResult, Cx};
use std::ffi::{c_char, CStr};
use std::path::Path;

/// # Safety
/// `name` must point to the driver's NUL-terminated UTF-8 fixture name.
#[no_mangle]
pub unsafe extern "C" fn solid_check_picker_reply(name: *const c_char, save: bool) {
    // The caller keeps this NUL-terminated file name alive throughout the call.
    let name = unsafe { CStr::from_ptr(name) }.to_str().unwrap();
    assert_eq!(Path::new(name).file_name().unwrap().to_str(), Some(name));
    let path = Path::new(&std::env::var_os("SOLID_DIALOG_CHECK_DIR").unwrap()).join(name);
    let result = RelayFileDialogResult {
        paths: vec![path.to_str().unwrap().into()],
        save,
        ..Default::default()
    };
    Cx::post_action(hosted_relay::file_dialog_action_from_relay(&result));
}

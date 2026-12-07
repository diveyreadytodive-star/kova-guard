//! Empty SBF program used as the target of registered upgrade-authority rotations on devnet
//! (harness `live devnet-rotation`). Every call succeeds and does nothing.
#![no_std]

#[no_mangle]
pub extern "C" fn entrypoint(_input: *mut u8) -> u64 {
    0
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

#![allow(incomplete_features)]
#![feature(allocator_api)]
#![feature(generic_const_exprs)]
#![feature(pointer_is_aligned_to)]
#![feature(unsafe_cell_access)]
#![feature(slice_ptr_get)]
#![feature(str_from_raw_parts)]
#![no_main]

pub mod allocator;
pub mod glue;
pub mod logger;
pub mod quasi_uart;

pub mod integrations;

// use riscv_common::csr_read_word;
use riscv_common::zksync_os_finish_success;

#[global_allocator]
static GLOBAL_ALLOC: allocator::OptionalGlobalAllocator = allocator::OptionalGlobalAllocator;

unsafe fn workload() -> ! {
    crate::allocator::init_allocator(
        riscv_common::boot_sequence::heap_start(),
        riscv_common::boot_sequence::heap_end(),
    );

    // crate::integrations::vm2::run();
    crate::integrations::eravm::run();

    zksync_os_finish_success(&[1, 0, 0, 0, 0, 0, 0, 0]);
}

#[inline(never)]
fn main() -> ! {
    riscv_common::boot_sequence::init();

    unsafe { workload() }
}

#[link_section = ".init.rust"]
#[export_name = "_start_rust"]
unsafe extern "C" fn start_rust() -> ! {
    main()
}

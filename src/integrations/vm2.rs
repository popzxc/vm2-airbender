// use std::fmt::Write as _;

// use zkevm_opcode_defs::ethereum_types::Address;
// use zksync_vm2_interface::{CallframeInterface, StateInterface};

// use zksync_vm2::{
//     testonly::{initial_decommit, TestWorld},
//     ExecutionEnd, Program, Settings, VirtualMachine,
// };

pub fn run() {
    // crate::logger::LoggerTy::default()
    //     .write_str("Hello")
    //     .unwrap();

    // let address = Address::from_low_u64_be(0x_1234_5678_90ab_cdef);
    // let bytecode = include_bytes!("../bytecodes/call_far");
    // let mut world: TestWorld<()> = TestWorld::new(&[(address, Program::new(bytecode, false))]);
    // let program = initial_decommit(&mut world, address);

    // let mut vm = VirtualMachine::new(
    //     address,
    //     program,
    //     Address::zero(),
    //     &[],
    //     10000,
    //     Settings {
    //         default_aa_code_hash: [0; 32],
    //         evm_interpreter_code_hash: [0; 32],
    //         hook_address: 0,
    //     },
    // );
    // vm.run(&mut world, &mut ());
    // assert!(matches!(
    //     vm.run(&mut world, &mut ()),
    //     ExecutionEnd::Panicked
    // ));
    // assert_eq!(vm.current_frame().gas(), 0);
}

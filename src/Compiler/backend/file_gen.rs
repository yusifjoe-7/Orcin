use inkwell::targets::{
    CodeModel,
    FileType,
    InitializationConfig,
    RelocMode,
    Target,
    TargetMachine,
};

use inkwell::OptimizationLevel;

use std::path::Path;

pub fn generate_object_file(
    module: &inkwell::module::Module,
) -> Result<(), String> {

    // 1. Initialize native target
    Target::initialize_native(
        &InitializationConfig::default()
    ).map_err(|e| e.to_string())?;

    // 2. Get target triple
    let triple = TargetMachine::get_default_triple();

    // 3. Get target
    let target = Target::from_triple(&triple)
        .map_err(|e| e.to_string())?;

    // 4. Create target machine
    let target_machine = target
        .create_target_machine(
            &triple,
            "generic",
            "",
            OptimizationLevel::Default,
            RelocMode::Default,
            CodeModel::Default,
        )
        .ok_or("Failed to create TargetMachine")?;

    // 5. Set module target
    module.set_triple(&triple);

    // 6. Set data layout
    let data_layout = target_machine
        .get_target_data()
        .get_data_layout();

    module.set_data_layout(&data_layout);

    // 7. Verify LLVM IR
    module.verify()
        .map_err(|e| e.to_string())?;

    // 8. Generate object file
    target_machine
        .write_to_file(
            module,
            FileType::Object,
            Path::new("./build/obj/output.o"),
        )
        .map_err(|e| e.to_string())?;

    Ok(())
}
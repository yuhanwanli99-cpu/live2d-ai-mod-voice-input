fn main() -> std::process::ExitCode {
    match live2d_ai_mod_system::process::run(&live2d_ai_mod_voice_input::FACTORY) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("FAIL {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

use spx_option_synth::config::Config;
use std::process::Command;

#[test]
fn print_config_round_trips_to_defaults_without_data() {
    let output = Command::new(env!("CARGO_BIN_EXE_spx-option-synth"))
        .arg("print-config")
        .env_remove("SPX_SYNTH_DATA_DIR")
        .env_remove("SPX_SYNTH_BIND")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let config: Config = toml::from_str(std::str::from_utf8(&output.stdout).unwrap()).unwrap();
    assert_eq!(config, Config::default());
}

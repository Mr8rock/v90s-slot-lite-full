use slot_store::{read_slot_state, write_slot_state, Shader, SlotState};

#[test]
fn four_pass_survives_restart_without_changing_other_settings() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("Config")).unwrap();
    let mut state = SlotState::default();
    state.shader_gba = Shader::FourPass;
    state.shader_gb = Shader::FourPass;
    state.volume = 37;
    write_slot_state(dir.path(), &state).unwrap();
    state.shader_gba=Shader::Reflective;
    assert_eq!(read_slot_state(dir.path()), state);
}

#[test]
fn old_shader_keys_remain_compatible() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("Config")).unwrap();
    std::fs::write(dir.path().join("Config/slot.state"),
        "cart=\nbrightness=5\nblue_light=0\nvolume=37\nmuted=0\nclock_set=1\nutc_offset_min=480\nshader_gba=grid\nshader_gb=simpletex\nvolume=37\n").unwrap();
    let state = read_slot_state(dir.path());
    assert_eq!(state.shader_gba, Shader::Grid);
    assert_eq!(state.shader_gb, Shader::Simpletex);
    assert_eq!(state.volume, 37);
}

#[test]
fn legacy_gba_four_pass_migrates_to_reflective_without_changing_gb_or_gbc() {
 let d=tempfile::tempdir().unwrap();std::fs::create_dir(d.path().join("Config")).unwrap();
 std::fs::write(d.path().join("Config/slot.state"),"cart=\nbrightness=5\nblue_light=0\nvolume=37\nmuted=0\nclock_set=1\nutc_offset_min=480\nshader_gba=four-pass\nshader_gb=four-pass\nshader_gbc=four-pass\nvolume=37\n").unwrap();
 let s=read_slot_state(d.path());assert_eq!(s.shader_gba,Shader::Reflective);assert_eq!(s.shader_gb,Shader::FourPass);assert_eq!(s.shader_gbc,Shader::FourPass);assert_eq!(s.volume,37);
 write_slot_state(d.path(),&s).unwrap();let text=std::fs::read_to_string(d.path().join("Config/slot.state")).unwrap();assert!(text.contains("shader_gba=reflective\n"));assert!(text.contains("shader_gb=four-pass\n"));
}

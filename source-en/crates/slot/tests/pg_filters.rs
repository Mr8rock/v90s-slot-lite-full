mod common;
use slot::app::App;
fn playing(root:&std::path::Path)->App {
    let mut a=App::boot(root);a.set_snapshot(common::StubSnapshot::boxed());a.on_core_ready();
    for _ in 0..120 {a.update(1.0/60.0);} a
}
use slot_input::Action;
use slot_store::{GbPalette, Shader, SlotState, Platform, read_slot_state,write_slot_state};
use slot_ui::{QuickRow,QuickValue,Toast};

#[test]
fn pg_presets_are_gb_only_and_roundtrip_without_changing_other_platforms() {
    assert_eq!(Shader::GB.len(),7);assert_eq!(Shader::GBC.len(),5);
    for shader in [Shader::PgMono,Shader::PgGreen] {
        assert!(Shader::GB.contains(&shader));assert!(!Shader::GBC.contains(&shader));assert!(!Shader::GBA.contains(&shader));
        assert_eq!(Shader::parse(shader.name()),Some(shader));
        let d=common::tmp_root_with_carts(&[]);
        write_slot_state(d.path(),&SlotState{shader_gb:shader,..Default::default()}).unwrap();
        let read=read_slot_state(d.path());assert_eq!(read.shader_gb,shader);
        assert_eq!(read.shader_gbc,SlotState::default().shader_gbc);
    }
}
#[test]
fn gb_shader_shortcuts_force_greyscale_then_restore_the_saved_palette() {
    let d=common::tmp_root_with_gb_carts(&["Tetris"]);
    let chosen=GbPalette::parse("GBC Brown ↑").unwrap();
    write_slot_state(d.path(),&SlotState{cart:Some("Tetris".into()),cart_platform:Some(Platform::Gb),clock_set:true,shader_gb:Shader::FourPass,gb_palettes:true,gb_palette:chosen,..Default::default()}).unwrap();
    let mut a=playing(d.path());
    assert_eq!(a.playing_platform(),Platform::Gb);
    a.apply(Action::ShaderNext);
    assert_eq!(a.screen_shader(),Shader::PgMono);assert_eq!(a.gb_colors().core_name(),"Grayscale");
    assert_eq!(a.take_gb_colors().unwrap().core_name(),"Grayscale");
    assert_eq!(a.toast(),Some(Toast::ShaderPgMono));
    assert_eq!(a.quick_value(QuickRow::GbShader),Some(QuickValue::PgMono));
    a.apply(Action::ShaderNext);assert_eq!(a.screen_shader(),Shader::PgGreen);
    a.apply(Action::ShaderNext);assert_eq!(a.screen_shader(),Shader::Off);
    assert_eq!(a.gb_colors(),slot_store::GbColors::Palette(chosen));assert_eq!(a.take_gb_colors(),Some(slot_store::GbColors::Palette(chosen)));
    let saved=read_slot_state(d.path());assert_eq!(saved.gb_palette,chosen);assert!(saved.gb_palettes);
}
#[test]
fn pg_keeps_the_automatic_palette_preference_when_disabled() {
    let d=common::tmp_root_with_gb_carts(&["Tetris"]);
    write_slot_state(d.path(),&SlotState{cart:Some("Tetris".into()),cart_platform:Some(Platform::Gb),clock_set:true,shader_gb:Shader::PgGreen,gb_palettes:false,..Default::default()}).unwrap();
    let mut a=playing(d.path());
    assert_eq!(a.gb_colors().core_name(),"Grayscale");
    a.apply(Action::ShaderNext);assert_eq!(a.gb_colors(),slot_store::GbColors::Auto);
    assert!(!read_slot_state(d.path()).gb_palettes);
}
#[test]
fn localized_legacy_palette_names_still_parse_but_core_values_are_english() {
    assert_eq!(GbPalette::parse("灰阶"),GbPalette::parse("Grayscale"));
    assert_eq!(GbPalette::DEFAULT.core_name(),"DMG Green");
    assert_eq!(GbPalette::DEFAULT.label(),"DMG 经典绿");
    for p in GbPalette::all() {assert_eq!(GbPalette::parse(p.core_name()),Some(p));}
}

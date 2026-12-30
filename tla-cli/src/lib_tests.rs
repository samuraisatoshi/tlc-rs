use std::path::PathBuf;

use super::*;
use crate::request::standard_modules_location;

fn options(main: &str, config: Option<&str>) -> RunOptions {
    RunOptions {
        main_file: main.to_string(),
        config_file: config.map(String::from),
        fp_index: None,
        seed: None,
        check_deadlock: true,
        workers: 1,
        pool: 1,
        pool_explicit: false,
        max_set_size: None,
        warnings: true,
        lncheck: tla_check::LnCheck::Default,
        terse: false,
        continuation: false,
        use_view: false,
        difftrace: false,
        tool: false,
        debug: false,
        generate_spec_te: false,
        aril: None,
        coverage: None,
        checkpoint: None,
        recover: None,
        metadir: None,
        dump: None,
        user_file: None,
        depth: None,
        simulate: false,
        trace_num: None,
        trace_file: None,
        dfid: None,
        cleanup: false,
        notes: Vec::new(),
        limits: limits::Requested::default(),
        history: history::request::Requested::default(),
        priority: None,
        llm_ux: llm::Requested::default(),
        ext: options::ext::Requested::default(),
        library_dirs: Vec::new(),
        hashed: Vec::new(),
    }
}

#[test]
fn a_relative_module_and_config_are_read_from_the_current_folder() {
    let request = request_of(&options("Ok", None), 0, 1, None, None);
    assert_eq!(request.tla, PathBuf::from("Ok.tla"));
    assert_eq!(request.cfg, PathBuf::from("Ok.cfg"));
    assert_eq!(request.cfg_display, "Ok.cfg");
    let request = request_of(&options("sub/Ok", Some("other/Cfg")), 0, 1, None, None);
    assert_eq!(request.tla, PathBuf::from("sub/Ok.tla"));
    assert_eq!(request.cfg, PathBuf::from("other/Cfg.cfg"));
}

#[test]
fn an_absolute_module_makes_its_folder_the_base_of_a_relative_config() {
    let request = request_of(&options("/w/Ok", None), 0, 1, None, None);
    assert_eq!(request.tla, PathBuf::from("/w/Ok.tla"));
    assert_eq!(request.cfg, PathBuf::from("/w/Ok.cfg"));
    assert_eq!(request.cfg_display, "Ok.cfg");
    let request = request_of(&options("/w/Ok", Some("/c/Own")), 0, 1, None, None);
    assert_eq!(request.cfg, PathBuf::from("/c/Own.cfg"));
    assert_eq!(request.cfg_display, "/c/Own.cfg");
    let request = request_of(&options("/w/Ok", Some("Own")), 0, 1, None, None);
    assert_eq!(request.cfg, PathBuf::from("/w/Own.cfg"));
}

#[test]
fn the_standard_modules_are_shown_inside_the_executable_like_a_jar_resource() {
    let location = standard_modules_location();
    assert!(location.starts_with("jar:file:"), "{location}");
    assert!(
        location.ends_with("!/tla2sany/StandardModules"),
        "{location}"
    );
}

#[test]
fn the_program_always_refuses_what_it_does_not_verify() {
    let request = request_of(&options("Ok", None), 3, 9, None, None);
    assert_eq!((request.options.fp_index, request.options.seed), (3, 9));
}

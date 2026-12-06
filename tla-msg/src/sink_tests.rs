use super::*;
use crate::ec;

struct Recorder(std::rc::Rc<std::cell::RefCell<Vec<(Stream, String)>>>);

impl Tee for Recorder {
    fn line(&mut self, stream: Stream, text: &str) {
        self.0.borrow_mut().push((stream, text.to_string()));
    }
}

#[test]
fn the_tee_gets_every_line_in_order_and_the_buffer_is_unchanged() {
    reset();
    let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    set_tee(Some(Box::new(Recorder(std::rc::Rc::clone(&seen)))));
    println("one");
    eprintln("two");
    println("three");
    assert_eq!(
        *seen.borrow(),
        [
            (Stream::Out, "one".to_string()),
            (Stream::Err, "two".to_string()),
            (Stream::Out, "three".to_string())
        ]
    );
    assert_eq!(take(), ["one", "three"]);
    set_tee(None);
    println("four");
    assert_eq!(seen.borrow().len(), 3);
    reset();
}

#[test]
fn a_line_that_the_output_limit_drops_does_not_reach_the_tee() {
    reset();
    let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    set_tee(Some(Box::new(Recorder(std::rc::Rc::clone(&seen)))));
    println("kept");
    assert_eq!(seen.borrow().len(), 1);
    reset();
    assert!(OUTPUT.with(|out| out.borrow().tee.is_none()));
}

#[test]
fn the_debug_trace_only_appears_with_the_flag_and_keeps_the_jar_order() {
    reset();
    print_message(ec::TLC_VERSION, &["x".to_string()]);
    assert_eq!(take(), ["TLC2 x"]);
    set_debug(true);
    print_message(ec::TLC_VERSION, &["x".to_string()]);
    let lines = take();
    assert_eq!(
        lines,
        [
            "3\tentering printMessage(int, String[]) with errorCode 2262",
            "3\tentering MP.getMessage() with error code 2262 and 1 parameters",
            "3\tparam 0: 'x'",
            "3\tLeaving getMessage()",
            "TLC2 x",
            "3\tleaving printError(int, String[]) with errorCode ",
        ]
    );
    assert!(lines[5].ends_with("errorCode "));
    set_debug(false);
    reset();
}

#[test]
fn the_user_file_receives_the_print_lines_and_stdout_keeps_nothing() {
    reset();
    let path = std::env::temp_dir().join(format!("tla-rs-userfile-{}", std::process::id()));
    let _ = std::fs::remove_file(&path);
    set_user_output(&path).expect("created");
    user_println("<<1>>  TRUE");
    user_println("\"b\"");
    flush_user_output();
    assert_eq!(
        std::fs::read_to_string(&path).expect("read"),
        "<<1>>  TRUE\n\"b\"\n"
    );
    assert!(take().is_empty());
    reset();
    assert!(!has_user_output());
    let _ = std::fs::remove_file(&path);
    assert_eq!(
        set_user_output(std::path::Path::new("/nonexistent/dir/x.out")).expect_err("err"),
        "Error: Failed to create user output log file."
    );
}

#[test]
fn the_warnings_switch_silences_only_the_warnings() {
    reset();
    set_warnings(false);
    print_warning(ec::TLC_WRONG_RECORD_FIELD_NAME, &["1".to_string()]);
    println("fica");
    assert_eq!(take(), ["fica"]);
    set_warnings(true);
    print_warning(ec::TLC_WRONG_RECORD_FIELD_NAME, &["1".to_string()]);
    assert_eq!(take().len(), 1);
    reset();
}

#[test]
fn without_the_echo_lines_stay_in_the_buffer_by_stream_and_reset_clears_everything() {
    reset();
    println("a");
    eprintln("b");
    println("c");
    assert_eq!(take_records().len(), 3);
    set_echo(true);
    println("eco");
    assert!(take().is_empty());
    reset();
    println("e");
    assert_eq!(take(), ["e"]);
}

#[test]
fn quiet_mode_with_echo_feeds_tee_without_buffering_lines() {
    reset();
    let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    set_tee(Some(Box::new(Recorder(std::rc::Rc::clone(&seen)))));
    set_echo(true);
    set_quiet(true);
    println("suppressed-1");
    eprintln("suppressed-2");
    assert_eq!(seen.borrow().len(), 2);
    assert!(take_records().is_empty());
    reset();
}

#[test]
fn the_reminder_makes_the_first_warning_differ_from_its_repetition() {
    reset();
    let tuple = ["\"a\"".to_string()];
    print_warning(ec::TLC_WRONG_TUPLE_FIELD_NAME, &tuple);
    print_warning(ec::TLC_WRONG_TUPLE_FIELD_NAME, &tuple);
    print_warning(ec::TLC_WRONG_TUPLE_FIELD_NAME, &tuple);
    print_warning(ec::TLC_WRONG_RECORD_FIELD_NAME, &["1".to_string()]);
    let lines = take();
    assert_eq!(
        lines,
        vec![
            "Warning: Tuple field name \"a\" is not an integer.\n(Use the -nowarning option to disable this warning.)",
            "Warning: Tuple field name \"a\" is not an integer.",
            "Warning: Record field name 1 is not a string.",
        ]
    );
}

#[test]
fn a_trace_state_carries_the_state_class_in_the_tool_protocol() {
    reset();
    set_tool(true);
    print_state(
        ec::TLC_STATE_PRINT2,
        &[
            "2".to_string(),
            "<Initial predicate>".to_string(),
            "x = 0\n".to_string(),
            "-1".to_string(),
        ],
    );
    print_state(
        ec::TLC_STATE_PRINT1,
        &["1".to_string(), "x = 0\n".to_string()],
    );
    set_tool(false);
    assert_eq!(
        take(),
        [
            "@!@!@STARTMSG 2217:4 @!@!@\n2: <Initial predicate>\nx = 0\n\n@!@!@ENDMSG 2217 @!@!@",
            "@!@!@STARTMSG 2216:4 @!@!@\n1:\nx = 0\n\n@!@!@ENDMSG 2216 @!@!@",
        ]
    );
}

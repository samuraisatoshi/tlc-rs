use super::*;

fn lines(text: &[&str]) -> Vec<String> {
    text.iter().map(|line| line.to_string()).collect()
}

#[test]
fn a_line_gives_its_characters_then_a_newline_then_the_next_line() {
    let source = lines(&["ab", "de"]);
    let mut reader = CharReader::new(&source, 0, 0, 1, 2);
    assert_eq!(reader.next_char(), 'a');
    assert_eq!(reader.next_char(), 'b');
    assert_eq!(reader.next_char(), '\n');
    assert_eq!(reader.next_char(), 'd');
    assert_eq!(reader.next_char(), 'e');
    assert_eq!(reader.next_char(), '\t');
    assert_eq!(reader.line(), 1);
}

#[test]
fn the_reader_stops_at_the_last_column() {
    let source = lines(&["abc", "de"]);
    let mut reader = CharReader::new(&source, 0, 0, 0, 1);
    assert_eq!(reader.next_char(), 'a');
    assert_eq!(reader.next_char(), '\t');
}

#[test]
fn a_tab_expands_to_the_next_eight_column_stop() {
    let source = lines(&["a\tb"]);
    let mut reader = CharReader::new(&source, 0, 0, 0, 3);
    assert_eq!(reader.next_char(), 'a');
    for column in 2..=8 {
        assert_eq!(reader.next_char(), ' ', "coluna {column}");
        assert_eq!(reader.column(), column);
    }
    assert_eq!(reader.next_char(), 'b');
}

#[test]
fn backspace_returns_the_previous_character() {
    let source = lines(&["ab"]);
    let mut reader = CharReader::new(&source, 0, 0, 0, 2);
    assert_eq!(reader.next_char(), 'a');
    reader.backspace();
    assert_eq!(reader.next_char(), 'a');
    assert_eq!(reader.column(), 1);
}

#[test]
fn peek_returns_the_rest_of_the_line_without_consuming_it() {
    let source = lines(&["  x = 1", "next"]);
    let mut reader = CharReader::new(&source, 0, 0, 1, 4);
    assert_eq!(reader.peek(), "x = 1\n");
    assert_eq!(reader.next_char(), 'x');
}

#[test]
fn peek_at_the_end_of_the_input_is_a_tab() {
    let source = lines(&["ab"]);
    let mut reader = CharReader::new(&source, 0, 0, 0, 2);
    assert_eq!(reader.next_char(), 'a');
    assert_eq!(reader.next_char(), 'b');
    assert_eq!(reader.peek(), "\t");
}

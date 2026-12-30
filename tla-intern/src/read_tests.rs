//! Fixtures of CD-TLARS-108 (T03): a search thread reads the text of a name that it has read before
//! without the table lock (design D2).
//!
//! The first test must fail on the code before the card: `with_text` took the one global lock, and
//! the pool measured 12% of its thread time at 8 threads waiting there. The other two pass on both
//! and guard what D2 changes: a reset, and a reader while another thread interns.

use std::sync::mpsc;
use std::time::Duration;

use super::*;

fn alone() -> Exclusive {
    let gate = exclusive();
    reset();
    gate
}

#[test]
fn a_text_that_a_thread_has_read_reads_again_while_the_table_lock_is_held() {
    let _alone = alone();
    let tok = intern("alpha");
    let (ready_sender, ready) = mpsc::channel();
    let (go_sender, go) = mpsc::channel::<()>();
    let (done_sender, done) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        // The first read of a thread may take the lock. The second one must not.
        let _ = with_text(tok, |text| text.len());
        ready_sender.send(()).expect("ready");
        go.recv().expect("go");
        done_sender
            .send(with_text(tok, |text| text.to_string()))
            .expect("done");
    });
    ready.recv().expect("the reader is warm");
    let held = table();
    go_sender.send(()).expect("go");
    let answer = done.recv_timeout(Duration::from_secs(2));
    drop(held);
    reader.join().expect("the reader did not panic");
    assert_eq!(
        answer.ok().flatten(),
        Some("alpha".to_string()),
        "a read of a known text waited for the table lock"
    );
}

/// A reset starts a new table. A thread that read the old table must not see its texts again.
#[test]
fn a_reset_hides_the_old_texts_from_a_thread_that_has_read_them() {
    let _alone = alone();
    let tok = intern("old");
    let (ready_sender, ready) = mpsc::channel();
    let (go_sender, go) = mpsc::channel::<()>();
    let (done_sender, done) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        assert_eq!(
            with_text(tok, |text| text.to_string()).as_deref(),
            Some("old")
        );
        ready_sender.send(()).expect("ready");
        go.recv().expect("go");
        done_sender
            .send(with_text(tok, |text| text.to_string()))
            .expect("done");
    });
    ready.recv().expect("the reader is warm");
    reset();
    assert_eq!(intern("new"), tok, "the new table starts at number 1 again");
    go_sender.send(()).expect("go");
    let answer = done.recv().expect("an answer");
    reader.join().expect("the reader did not panic");
    assert_eq!(answer.as_deref(), Some("new"));
}

/// Readers keep reading while one thread interns new names. Every read of a number that exists
/// gives the text of that number.
#[test]
fn readers_see_every_text_while_another_thread_interns() {
    let _alone = alone();
    let first = intern("n0");
    assert_eq!(first.get(), 1);
    let readers: Vec<_> = (0..4)
        .map(|_| {
            std::thread::spawn(move || {
                for _ in 0..20_000 {
                    let count = len();
                    for number in 1..=count as u32 {
                        let want = format!("n{}", number - 1);
                        let got = with_text(Tok(number), |text| text.to_string());
                        assert_eq!(got.as_deref(), Some(want.as_str()));
                    }
                    if count >= 64 {
                        break;
                    }
                }
            })
        })
        .collect();
    for number in 1..64 {
        intern(&format!("n{number}"));
        std::thread::yield_now();
    }
    for reader in readers {
        reader.join().expect("a reader saw a wrong text");
    }
}

/// D2: a reader that interns inside its own read takes no second borrow of the copy. The text it
/// holds stays valid, and the name it just interned is readable at once.
#[test]
fn a_read_that_interns_inside_sees_the_new_name() {
    let _alone = alone();
    let outer = intern("outer");
    let seen = with_text(outer, |text| {
        let late = intern("late");
        let inner = with_text(late, |late| late.to_string());
        format!("{text}+{}", inner.unwrap_or_else(|| "?".to_string()))
    });
    assert_eq!(seen.as_deref(), Some("outer+late"));
}

#[test]
fn text_of_reads_a_cached_token_while_the_table_lock_is_held() {
    let _alone = alone();
    let tok = intern("level");
    let (ready_sender, ready) = mpsc::channel();
    let (go_sender, go) = mpsc::channel::<()>();
    let (done_sender, done) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        let _ = text_of(tok);
        ready_sender.send(()).expect("ready");
        go.recv().expect("go");
        done_sender.send(text_of(tok)).expect("done");
    });
    ready.recv().expect("the reader is warm");
    let held = table();
    go_sender.send(()).expect("go");
    let answer = done.recv_timeout(Duration::from_secs(2));
    drop(held);
    reader.join().expect("the reader did not panic");
    assert_eq!(
        answer.ok().flatten().as_deref(),
        Some("level"),
        "text_of on a cached token waited for the table lock"
    );
}

#[test]
fn text_of_hides_old_texts_after_reset() {
    let _alone = alone();
    let tok = intern("old");
    let (ready_sender, ready) = mpsc::channel();
    let (go_sender, go) = mpsc::channel::<()>();
    let (done_sender, done) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        assert_eq!(text_of(tok).as_deref(), Some("old"));
        ready_sender.send(()).expect("ready");
        go.recv().expect("go");
        done_sender.send(text_of(tok)).expect("done");
    });
    ready.recv().expect("the reader is warm");
    reset();
    assert_eq!(intern("new"), tok);
    go_sender.send(()).expect("go");
    let answer = done.recv().expect("an answer");
    reader.join().expect("the reader did not panic");
    assert_eq!(answer.as_deref(), Some("new"));
}

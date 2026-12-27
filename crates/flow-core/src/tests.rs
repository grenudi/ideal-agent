//! The core asked with nothing around it: messages and changes in, numbers and names out.
use super::*;

/// A flow told step by step: `by`, then a message to these names, or a change.
#[derive(Default)]
struct Told(Flow);

fn names(all: &str) -> Vec<String> {
    list(&Some(all.into())).map(String::from).collect()
}

impl Told {
    fn says(mut self, by: &str, to: &str, tags: &str) -> Told {
        let message = Message {
            by: by.into(),
            proved: true,
            to: names(to),
            tags: names(tags),
            text: "words".into(),
            ..Message::default()
        };
        self.0.say(message, String::new()).unwrap();
        self
    }

    fn change(mut self, name: &str, change: Change) -> Told {
        self.0
            .change(
                name.into(),
                change,
                "x".into(),
                String::new(),
                String::new(),
            )
            .unwrap();
        self
    }

    fn adds(self, name: &str, adds: &str) -> Told {
        let change = Change::Includes {
            adds: names(adds),
            removes: vec![],
        };
        self.change(name, change)
    }

    fn removes(self, name: &str, removes: &str) -> Told {
        let change = Change::Includes {
            adds: vec![],
            removes: names(removes),
        };
        self.change(name, change)
    }

    fn calls(&self, n: usize) -> Vec<&str> {
        let entries = self.0.entries();
        called(entries, &entries[n - 1]).into_iter().collect()
    }

    fn finds(&self, name: &str) -> Vec<u64> {
        let found = found(self.0.entries(), name);
        found.into_iter().map(|e| e.n).collect()
    }
}

/// The evening the flow was thought of.
fn evening() -> Told {
    Told::default()
        .adds("#people", "mll")
        .adds("#shared_room", "mll,c-t-o,b-ikb-o,b-ia-o")
        .says("mll", "", "#shared_room")
        .says("b-ikb-o", "", "#shared_room,#rooms")
        .adds("#linuxphone", "#walleyelane,#suryalane")
        .adds("#walleyelane", "lc-w-o,#modem")
        .change("#linuxphone", Change::Answers(Some("c-t-o".into())))
        .says("lc-w-o", "", "#modem")
        .says("mll", "", "#linuxphone")
}

#[test]
fn a_persons_message_calls_its_room_and_an_agents_only_whom_it_names() {
    let told = evening().says("b-ia-o", "b-ikb-o", "#shared_room");
    assert_eq!(told.calls(3), ["b-ia-o", "b-ikb-o", "c-t-o"]);
    assert!(told.calls(4).is_empty());
    assert_eq!(told.calls(10), ["b-ikb-o"]);
}

#[test]
fn a_person_naming_somebody_calls_only_them() {
    let told = evening().says("mll", "b-ia-o", "#shared_room");
    assert_eq!(told.calls(10), ["b-ia-o"]);
}

#[test]
fn a_big_room_calls_the_one_who_answers_for_it_and_everyone_only_when_said() {
    let told = evening().says("mll", "everyone", "#linuxphone");
    assert_eq!(told.calls(9), ["c-t-o"]);
    assert_eq!(told.calls(10), ["c-t-o", "lc-w-o"]);
    // nobody answers any more, and nobody is in it directly
    let told = told
        .change("#linuxphone", Change::Answers(None))
        .says("mll", "", "#linuxphone");
    assert!(told.calls(12).is_empty());
}

#[test]
fn who_left_was_called_then_and_is_not_called_now() {
    let told = evening()
        .removes("#shared_room", "b-ikb-o")
        .says("mll", "", "#shared_room");
    assert_eq!(told.calls(3), ["b-ia-o", "b-ikb-o", "c-t-o"]);
    assert_eq!(told.calls(11), ["b-ia-o", "c-t-o"]);
}

#[test]
fn a_name_finds_what_is_below_it_as_it_stands_now() {
    let told = evening();
    assert_eq!(told.finds("#linuxphone"), [5, 6, 7, 8, 9]);
    assert_eq!(told.finds("lc-w-o"), [8]);
    // at entry 4 the name did not exist
    let then = as_of(told.0.entries(), 4);
    assert!(found(then, "#linuxphone").is_empty());
    // put under a name later, a tag finds the messages from before
    assert_eq!(told.adds("#talk", "#rooms").finds("#talk"), [4, 10]);
}

#[test]
fn two_names_that_mean_the_same_find_the_same() {
    let told = Told::default()
        .says("a", "", "#tg")
        .says("a", "", "#telegram")
        .change("#tg", Change::Same("#telegram".into()));
    assert_eq!(told.finds("#tg"), [1, 2, 3]);
    assert_eq!(told.finds("#telegram"), [1, 2, 3]);
}

#[test]
fn names_that_include_each_other_end() {
    let told = Told::default().adds("#a", "#b").adds("#b", "#a,x");
    let below: Vec<&str> = below(told.0.entries(), "#a").into_iter().collect();
    assert_eq!(below, ["#a", "#b", "x"]);
}

#[test]
fn what_could_not_be_found_or_followed_is_refused() {
    let say = |by: &str, to: &str, tags: &str, text: &str, reply_to| {
        let message = Message {
            by: by.into(),
            to: names(to),
            tags: names(tags),
            text: text.into(),
            reply_to,
            ..Message::default()
        };
        Flow::default().say(message, String::new()).cloned()
    };
    assert_eq!(say("a", "", "", "x", None), Err(Refused::NamesNothing));
    assert_eq!(say("a", "", "#b", " ", None), Err(Refused::Empty));
    assert_eq!(
        say("#a", "", "#b", "x", None),
        Err(Refused::NoName("#a".into()))
    );
    assert_eq!(
        say("a", "", "#B", "x", None),
        Err(Refused::NoName("#B".into()))
    );
    assert_eq!(
        say("a", "", "#b", "x", Some(3)),
        Err(Refused::NoSuchEntry(3))
    );
}

#[test]
fn an_unproved_writer_is_said_and_a_redacted_text_is_gone() {
    let mut flow = Flow::default();
    let message = Message {
        by: "a".into(),
        tags: names("#b"),
        text: "hunter2".into(),
        ..Message::default()
    };
    assert!(flow.say(message, "now".into()).unwrap().unproved.is_some());
    flow.redact(1, "b".into()).unwrap();
    let entry = &flow.entries()[0];
    assert_eq!((entry.n, entry.text.as_str()), (1, ""));
    assert_eq!(entry.redacted.as_deref(), Some("b"));
    assert_eq!(flow.redact(2, "b".into()), Err(Refused::NoSuchEntry(2)));
}

#[test]
fn entries_out_of_their_order_are_no_flow() {
    let mut entries = evening().0.entries().to_vec();
    entries.remove(1);
    assert_eq!(Flow::of(entries).err(), Some(Refused::OutOfOrder(2, 3)));
}

#[test]
fn a_room_under_another_name_is_called_too() {
    let told = Told::default()
        .adds("#people", "mll")
        .adds("#tg", "anna")
        .change("#telegram", Change::Same("#tg".into()))
        .says("mll", "", "#telegram")
        .change("#telegram", Change::NotSame("#tg".into()))
        .says("mll", "", "#telegram");
    assert_eq!(told.calls(4), ["anna"]);
    assert!(told.calls(6).is_empty());
}

#[test]
fn a_word_that_only_looks_like_a_name_takes_no_call_away() {
    let told = evening().says("mll", "dataclass", "#shared_room").says(
        "mll",
        "dataclass,b-ia-o",
        "#shared_room",
    );
    assert_eq!(told.calls(10), ["b-ia-o", "b-ikb-o", "c-t-o", "dataclass"]);
    assert_eq!(told.calls(11), ["b-ia-o", "dataclass"]);
}

#[test]
fn somebody_named_before_they_came_is_called_all_the_same() {
    let told = evening().says("b-ia-o", "b-new-o", "#rooms");
    assert_eq!(told.calls(10), ["b-new-o"]);
}

#[test]
fn who_counts_as_a_person_is_changed_by_no_other_name() {
    let mut flow = Flow::default();
    let mut refused = |name: &str, change: Change| {
        let done = flow.change(
            name.into(),
            change,
            "x".into(),
            String::new(),
            String::new(),
        );
        matches!(done, Err(Refused::NoName(_)))
    };
    assert!(refused("#agents", Change::Same(PEOPLE.into())));
    assert!(refused(PEOPLE, Change::Same("#agents".into())));
    let adds = Change::Includes {
        adds: names("#agents"),
        removes: vec![],
    };
    assert!(refused(PEOPLE, adds));
}

#[test]
fn what_was_read_from_a_redacted_text_goes_with_it() {
    let mut told = Told::default().says("a", "horsebattery", "#staple9");
    told.0.redact(1, "b".into()).unwrap();
    let entry = &told.0.entries()[0];
    assert!(entry.to.is_none() && entry.tags.is_none());
}

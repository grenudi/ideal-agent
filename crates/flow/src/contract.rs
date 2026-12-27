//! flow's inputs, declared once with argenv: every flag and variable its commands read.
use argenv_resolve::*;

contract! {
    /// Where the flow is kept.
    FLOW_DIR: String = Input {
        key:         "flow_dir",
        ty:          Type::Path,
        env:         Some(Env { name: "FLOW_DIR", ..Env::EMPTY }),
        summary:     "The folder the flow is kept in, its owner's alone (default: flow under XDG_DATA_HOME, else under ~/.local/share)",
        ..Input::EMPTY
    };
    /// The user's data folder.
    XDG_DATA_HOME: String = Input {
        key:         "xdg_data_home",
        ty:          Type::Path,
        env:         Some(Env { name: "XDG_DATA_HOME", ..Env::EMPTY }),
        summary:     "The user's data folder, when it is not ~/.local/share",
        ..Input::EMPTY
    };
    /// The user's home.
    HOME: String = Input {
        key:         "home",
        ty:          Type::Path,
        env:         Some(Env { name: "HOME", ..Env::EMPTY }),
        summary:     "The user's home, under which the flow is kept by default",
        ..Input::EMPTY
    };
    /// What the command is asked about, or what is said.
    WHAT: String = Input {
        key:         "what",
        ty:          Type::String,
        arg:         Some(Arg { value_name: "WHAT", ..Arg::positional(0) }),
        summary:     "say: the text, or @- for standard input; name, who and show: the name (#shared_room, b-ikb-o); out: the entry's number",
        ..Input::EMPTY
    };
    /// Who writes.
    BY: String = Input {
        key:         "by",
        ty:          Type::String,
        arg:         Some(Arg { value_name: "NAME", ..Arg::long("by") }),
        summary:     "say, name, out: who writes, by the short name of the role (b-ikb-o)",
        ..Input::EMPTY
    };
    /// For what a front end brings.
    UNPROVED: String = Input {
        key:         "unproved",
        ty:          Type::Bool,
        arg:         Some(Arg::long("unproved")),
        summary:     "say: nothing vouches that --by wrote it (a front end brings it): every reader is told. Only so is anything written as one of #people",
        ..Input::EMPTY
    };
    /// The entry a message answers.
    TO: String = Input {
        key:         "reply_to",
        ty:          Type::Uint,
        arg:         Some(Arg { value_name: "N", ..Arg::long("reply-to") }),
        summary:     "say: the entry it answers",
        ..Input::EMPTY
    };
    /// A name that means the same.
    SAME: String = Input {
        key:         "same",
        ty:          Type::String,
        arg:         Some(Arg { value_name: "NAME", ..Arg::long("same") }),
        summary:     "name: another tag that means the same, so that each finds what the other does",
        ..Input::EMPTY
    };
    /// Names taken in.
    ADDS: String = Input {
        key:         "adds",
        ty:          Type::String,
        arg:         Some(Arg { value_name: "NAMES", ..Arg::long("adds") }),
        summary:     "name: the names it takes in, joined by commas",
        ..Input::EMPTY
    };
    /// Names let go.
    REMOVES: String = Input {
        key:         "removes",
        ty:          Type::String,
        arg:         Some(Arg { value_name: "NAMES", ..Arg::long("removes") }),
        summary:     "name: the names it lets go, joined by commas",
        ..Input::EMPTY
    };
    /// Who answers.
    ANSWERS: String = Input {
        key:         "answers",
        ty:          Type::String,
        arg:         Some(Arg { value_name: "NAME", ..Arg::long("answers") }),
        summary:     "name: who answers for it from now on; - for nobody",
        ..Input::EMPTY
    };
    /// A name that does not mean the same any more.
    NOT_SAME: String = Input {
        key:         "not_same",
        ty:          Type::String,
        arg:         Some(Arg { value_name: "NAME", ..Arg::long("not-same") }),
        summary:     "name: takes back a --same",
        ..Input::EMPTY
    };
    /// Why a name is changed.
    WHY: String = Input {
        key:         "why",
        ty:          Type::String,
        arg:         Some(Arg { value_name: "TEXT", ..Arg::long("why") }),
        summary:     "name: why, in the writer's words",
        ..Input::EMPTY
    };
    /// The flow as it stood.
    AS_OF: String = Input {
        key:         "as_of",
        ty:          Type::Uint,
        arg:         Some(Arg { value_name: "N", ..Arg::long("as-of") }),
        summary:     "show, who: the flow as it stood at entry N",
        ..Input::EMPTY
    };
    /// Only what is new.
    AFTER: String = Input {
        key:         "after",
        ty:          Type::Uint,
        arg:         Some(Arg { value_name: "N", ..Arg::long("after") }),
        summary:     "show: only the entries after N",
        ..Input::EMPTY
    };
    /// For whom a wait waits.
    AS: String = Input {
        key:         "as",
        ty:          Type::String,
        arg:         Some(Arg { value_name: "NAME", ..Arg::long("as") }),
        summary:     "wait: whose calls are waited for",
        ..Input::EMPTY
    };
}

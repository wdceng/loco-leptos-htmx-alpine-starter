//! The controls' classes, one constant a look: the column, the headings,
//! the fields, the buttons, the links. The shell (`views/layout.rs`)
//! re-exports them, so a page takes them from there. Each is a whole
//! literal, so Tailwind's scanner picks its class names up from here.

/// The centred prose column shared by the landmarks: capped width, centred
/// by auto margins, side padding for narrow screens, at least the screen's
/// safe-area inset on each side (`--safe-area-left/right`,
/// style/tailwind.css), so a phone on its side keeps the text clear of its
/// camera. Defined once here; Tailwind's scanner picks the class names up
/// from this string. The 429 page (views/too_many_requests.rs) uses it too.
pub const COLUMN: &str = "mx-auto max-w-3xl pl-[max(1.5rem,var(--safe-area-left))] pr-[max(1.5rem,var(--safe-area-right))]";

/// The <body> classes, shared with the 429 page.
pub const BODY: &str = "min-h-dvh bg-surface text-ink";

/// A page's heading, its `<h1>`.
pub const TITLE: &str = "text-4xl font-bold tracking-tight";

/// The line under a page's heading. A typed value in it (an address)
/// breaks inside a word rather than overflow.
pub const LEAD: &str = "mt-4 text-lg text-ink-muted wrap-break-word";

/// A field's label, over it. A label after another field adds its margin
/// (`format!("mt-6 {LABEL}")`).
pub const LABEL: &str = "block font-semibold";

/// A text field, and its one refused look: red from its own
/// `aria-invalid`, which the server sets on a refused field and Alpine as
/// the visitor leaves one, so a screen reader hears what the eye sees.
pub const FIELD: &str = "mt-2 block min-h-11 w-full rounded-md border border-ink-muted px-3 py-2 aria-invalid:border-2 aria-invalid:border-danger";

/// The refusal's look: the line saying why a field was refused, above the
/// form, an alert the field's `aria-describedby` points at. A form's lines
/// add their margin (`mt-6`), the failed move's line its place.
pub const PROBLEM: &str = "font-semibold text-danger";

/// The line saying what was just done, above the form: read out politely,
/// never in the refusal's red.
pub const SAID: &str = "mt-6 font-semibold";

/// Every button's shape: a finger's height (`min-h-11`). A macro, so the
/// buttons below are whole literals the stylesheet's scan reads.
macro_rules! button_shape {
    () => {
        "mt-6 min-h-11 rounded-md px-4 py-2 font-semibold"
    };
}

/// A submit button's busy look: while htmx sends the form (`aria-busy` on
/// the form, through Alpine) after 200 ms, so a fast answer never shows it.
macro_rules! busy_look {
    () => {
        "transition-opacity busy:pointer-events-none busy:opacity-60 busy:delay-200"
    };
}

/// A form's submit button, with the busy look. Never `disabled`, which
/// drops the button's name and value from the post.
pub const BUTTON: &str = concat!(
    button_shape!(),
    " bg-primary text-on-primary ",
    busy_look!()
);

/// The main button of a step that can't be undone: [`BUTTON`] in the
/// danger colour, its busy look too.
pub const DANGER_BUTTON: &str =
    concat!(button_shape!(), " bg-danger text-on-danger ", busy_look!());

/// A secondary button: a dialog's "Cancel", the code page's "Mail me a new
/// code". The main button's shape, its outline alone, the busy look too
/// (`busy:` reaches a submit button alone, so a Cancel never takes it).
pub const QUIET_BUTTON: &str = concat!(
    button_shape!(),
    " border border-ink-muted text-ink ",
    busy_look!()
);

/// Every link's tap target, a finger's height (`min-h-11`, 44px): a macro,
/// so each link's class is a whole literal the stylesheet's scan reads.
/// The shell's own links take it too.
macro_rules! tap_target {
    () => {
        "inline-flex min-h-11 items-center"
    };
}
pub(crate) use tap_target;

/// A link standing on its own line, the next step from a page: the way
/// home under a notice, the sign-in page's ways to sign up or start over.
/// Never in running text, where a link is told by more than its colour.
pub const LINK: &str = concat!(tap_target!(), " font-semibold text-primary");

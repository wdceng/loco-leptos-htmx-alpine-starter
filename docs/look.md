# The look

Tailwind's defaults, the colour roles in `style/tailwind.css`, and the
parts in `src/views/parts.rs`. Read before adding anything that floats
or covers.

- **Colours by role alone:** `primary`, `surface` (the page behind
  everything), `ink`, `ink-muted`, `danger`, and `on-primary`,
  `on-danger` for text on those fills, `veil` behind a dialog. Never a
  scale step (`gray-950`) or `white` in a view.

## What floats over what

One scale, lowest first. Every `z-` in the code is one of these.

| Step | What stands there |
|---|---|
| none | the page itself |
| `z-10` | the loading bar (`#page-loading`, `style/tailwind.css`) and the line of a move that never loaded (`PAGE_NOT_LOADED`, `src/views/layout.rs`), apart on screen: the bar on the top edge, the line under the header |
| `z-20` | the skip link while it has focus (`src/views/layout.rs`) |
| the top layer | a dialog (`Dialog`, a modal `<dialog>`), over everything, with no `z-` at all |

- **A new part that floats takes a step here first.** Between two steps,
  leave room: the next is `z-5` under the loading bar, or `z-15` between
  it and the skip link.
- **The top layer needs no `z-`:** the browser puts a modal dialog and a
  popover there.

## The parts

| Part | Component | Notes |
|---|---|---|
| A dialog over the page | `Dialog`, `DialogCancel`, opened by `opens` | A modal `<dialog>`: the page under it inert, the focus on Cancel; Escape, a press outside and Cancel close it |
| The main button of a step that can't be undone | `DANGER_BUTTON` (`src/views/layout.rs`) | `BUTTON`'s shape in the danger colour, all three buttons from one shape |
| A secondary button | `QUIET_BUTTON` (`src/views/layout.rs`) | A dialog's Cancel, the code page's "Mail me a new code"; a submit one takes the busy look |
| A part folded under its heading | `Fold` | The native `<details>` |
| A count beside what it counts | `Badge` | The number to the eye, the number and its words to a screen reader |

All of them are on `/e2e/parts`, which the browser tests alone can open:
their health checks run there (tap targets, no sideways scroll, the
accessibility audit).

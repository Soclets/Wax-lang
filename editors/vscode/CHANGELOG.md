# Changes

## 0.3.0

- Suggestions know where the cursor is: Wax's own reading and checking of the script says what fits there, a value of
  the wanted type, a field, a case not handled yet, a type, a keyword its block allows, and nothing a run would refuse.
- The Outline panel, folding by block, every use of a name picked out, Format Document, a call's parameters shown as
  it's typed, and finding a name in every script of the workspace.
- The debugger follows every script a game loads, and in a game, stepping back reaches before its last call, where
  the past can be looked at, not changed.

## 0.2.0

- Under Solarized Dark and Solarized Light, `.wax` files take Unio's colours by default, with a setting to turn it off.
- A breakpoint pauses only its own script: in a game, its other scripts carry on.
- Enter after a line that opens a block writes its `end`, and a procedure picked from the dropdown comes with `()`.
- Where a type goes, as after `->`, the dropdown has types.
- No grey text from other extensions, such as Copilot, in `.wax` files (D198).
- The debugger can change a paused script's `mut` names of every type, records, lists, `Dict`s and units included.

## 0.1.0

The first version: the language server, colouring, the Unio themes, the Run and Debug buttons, and pause marks.

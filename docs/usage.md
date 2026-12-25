# Using Tally

## Arithmetic

Type an expression on the keyboard or press keys on the keypad:

- Standard operator precedence applies (`×` and `÷` bind tighter than `+` and `−`), and parentheses `( )` override precedence.
- A number followed immediately by `(` or a `)` followed by a number or `(` multiplies implicitly (for example, `2(3 + 4)` evaluates to `14`).
- The `%` key treats `50%` as `0.5`, `200 × 15%` as `30`, and `200 + 10%` as `220` (`200` plus 10% of `200`).
- All arithmetic runs in normalized exact base-10 decimals with 28 digits of internal precision and half-to-even rounding. Results display up to 16 significant digits with trailing zeros removed.
- While you type a valid expression, a dimmed preview below the readout shows the live result before you press `=`.
- After pressing `=`, typing an operator continues from the result, while typing a digit or decimal point starts a fresh expression.

## Editing and clearing

- Backspace (`⌫`) deletes the last character of the current expression. After evaluation, it clears the evaluated result back to `0`.
- Clear Entry (`C` or `Delete`) removes the current number or trailing token without wiping the rest of the expression.
- All Clear (`AC` or `Escape`) resets the expression, result, and any error state to `0`.
- Toggle Sign (`+/−`) negates the current number or evaluated result.

## Calculation history

Press `F8`, press the History button on the toolbar, or choose Show History from the window menu to open the history panel. In wide windows it docks beside the calculator; in compact windows it slides over as a drawer.

- Click any past entry to reuse its result in the current expression (replacing a blank or evaluated display, or inserting after an operator or opening parenthesis).
- Clear History removes all saved entries for the session and shows a toast with an Undo button to restore them.

## Clipboard

- Copy (`Ctrl+C`) copies the current result (or live preview) in plain ASCII format (for example, `-42.5`).
- Paste (`Ctrl+V`) accepts numbers or arithmetic expressions containing ASCII or typographic operators (`−`, `×`, `÷`) and comma decimal separators.

## Keyboard shortcuts

| Action | Shortcut |
| --- | --- |
| Enter digits and decimal point | `0`-`9`, `.`, `,`, numpad `0`-`9`, numpad `.` |
| Operators | `+`, `-`, `*`, `/`, `%`, `(`, `)`, numpad `+`, `-`, `*`, `/` |
| Evaluate expression | `Enter`, `Return`, numpad `Enter`, `=` |
| Delete last character | `Backspace` |
| Clear current entry | `Delete` |
| All clear | `Escape` |
| Copy result | `Ctrl+C` |
| Paste expression | `Ctrl+V` |
| Show or hide history | `F8` |

## Configuration and environment

Tally stores no configuration or state files on disk; calculation history lives in memory for the current session. Set `RUST_LOG=debug` to enable diagnostic logging on stderr.

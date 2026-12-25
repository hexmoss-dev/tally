# Security

Please report a vulnerability privately rather than in a public issue: through
[a private advisory](https://github.com/hexmoss-dev/tally/security/advisories/new) on
GitHub, or by mail to sachesi <xsachesi@pm.me>. Say what you found, how to reproduce it,
and which version you ran; a fix is worked out with you before anything is published.

Only the latest release gets fixes.

## What counts

Tally parses arithmetic expressions entered from the keyboard or pasted from the system
clipboard. The parts where a mistake matters most:

- Clipboard paste and expression parsing, where crafted or deeply nested input must stay
  bounded in length and parenthesis depth without panicking, overflowing the stack, or
  allocating unbounded memory.
- Exact decimal arithmetic, where large exponents or repeated multiplications must fail
  cleanly with an overflow error instead of wrapping or panicking.

An incorrect calculation result or layout glitch is a bug; please file it as an ordinary
issue.

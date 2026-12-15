# Slicing text by byte offset

A source location usually counts bytes. A Rust string also needs each
slice boundary to fall between UTF-8 characters. Check both conditions
when you turn a pair of offsets into a borrowed string.

## Extract a token from a fragment

Suppose a parser reads one line of a large source file. It reports tokens
using offsets from the start of the file. The line itself starts at byte
1,000. Use `relative_range` to convert the token's absolute span to offsets
inside this line.

Neither the view nor the span needs an allocator.

```rust
use sety::{Frame, Position, Span, unit::{Bit, Byte}};

struct Source;
impl Frame for Source { type Base = Bit; }
type Offset = Position<Source, Byte, u64>;
type Location = Span<Offset>;

#[sety::text]
struct TokenText(str);

fn token(line: &str, location: Location, token: Location) -> Option<&TokenText> {
    let local = location.relative_range(token)?;
    line.get(local).map(TokenText::from_str)
}

let line = "let café = 1";
let at = Offset::new;
let location = Location::try_new(at(1000)..at(1013)).unwrap();
let name = Location::try_new(at(1004)..at(1009)).unwrap();
assert_eq!(token(line, location, name).unwrap().as_str(), "café");

let cut = Location::try_new(at(1004)..at(1008)).unwrap();
assert!(token(line, location, cut).is_none());
```

The first check establishes order, containment and a fit in `usize` for
the **local** offsets. The second checks the actual string and its
character boundaries. The last example ends inside `é`. Even an empty
slice there would fail.

The caller must associate the correct line and file with `location`.
If the entire source is in memory, use `try_to_usize_range` directly
and then `str::get`. For arbitrary bytes, `[u8]::get` checks only bounds.

## Give a substring its own meaning

A valid field inside a message can have different requirements from the
whole message. Construct the destination [view](strings.md) explicitly.
For a checked token, use `try_from_str` and handle its [validation
error](validation.md). A parent value's validation does not establish
that a substring is a valid token.

To retain a shared buffer, check the local range against the actual
owner before slicing its storage handle. Attaching that new handle to a
checked domain validates the selected contents. Keep any advancing read
cursor separate from the complete stored value.

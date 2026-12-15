# Choosing a type

Start with the question a field answers. A file offset and a byte count
both measure bytes, but you use them for different things.

| Question | Example type | What it represents |
| --- | --- | --- |
| How much? | `ByteCount` | A [quantity](quantities.md) of bytes |
| Where? | `FileOffset` | A [position](positions.md) measured from the start of a file |
| Which part? | `FileRegion` | An ordered [span](spans.md) between two file offsets |
| How much per item? | `RecordSize` | A [rate](rates.md) in bytes per record |
| Which name? | `TopicName` | A [text value](strings.md) for a message topic |

## Read a declaration

A field's type tells you what the field means. For example, a download
can report how many bytes it has received and where to resume writing them.

```rust
use sety::unit::Byte;

#[sety::quantity(unit = Byte)]
struct ByteCount(u64);

#[sety::position(frame = Self, delta = ByteCount)]
struct FileOffset(u64);

let start = FileOffset::new(4096);
let received = ByteCount::new(512);
let resume_at = start.checked_add(received).unwrap();
assert_eq!(resume_at, FileOffset::new(4608));
```

- `Byte` is the **unit**. It tells you what one step means.
- `ByteCount` is a **quantity**. It stores how many steps there are.
  Its **scalar**, `u64`, is the number in memory.
- `FileOffset` is a **position**. Its **frame** tells you where zero is.
  Here `frame = Self` gives file offsets their own frame.
- `delta = ByteCount` says which quantity can move the position.
  The result of that move is another `FileOffset`.

Units and values belong to the same vocabulary. You can use a unit
like `Byte` from sety or [declare one](units.md) like `Packet` yourself.
If only one quantity needs it, `#[sety::quantity(unit = Self)]` lets
`PacketCount` introduce its own unit in the same declaration.

## Decide what to share

**Same unit, different jobs.** A payload size and a buffer capacity
both count bytes. If swapping them would be a bug, declare
`PayloadBytes(u32)` and `BufferCapacity(u32)` separately with `unit = Byte`.
Each declaration creates a distinct type.

**Different things to count.** A packet may carry several messages.
[Define units](units.md) for `Packet` and `Message` so the distinction
also survives in expressions such as bytes per message.

**Different origins.** A buffer might start partway through a file.
Use separate frames for `BufferOffset` and `FileOffset`. A frame identifies
the kind of origin. Your program still tracks which file is open.

See [declaring related types](declarations.md) for a complete file-format
example, or [using the core directly](core.md) to work with aliases.

# Validation and stable storage

A validated string checks a rule when raw data enters the domain.
Reading an existing typed view reuses that decision. This is useful
when a parser reads a name once and many functions use it afterwards.

## Choose a provider

Use one provider per [string declaration](strings.md). Put checked
declarations and their providers at module scope.

| Option | Provider |
| --- | --- |
| `validate = f` | Function returning `Result<(), sety::Error>` |
| `validate = f, validate_error = E` | Function returning `Result<(), E>` |
| `validate_as = P` | A type implementing `sety::Validate<str>` or `Validate<[u8]>` with its own `Error` |
| `validate_with = m` | Module exposing `m::validate` and `m::Error` |

`validate_as = Self` selects the domain itself. The predicate takes
`&str` or `&[u8]` for any input lifetime. Keep it deterministic and based
on the complete contents. Normalize before construction if needed.
Keep checked fields private and route [wire input](serde.md) through
the same constructor. Omit derives and field helper attributes on checked
declarations, even with `traits = explicit`. Write any extra trait implementations
against the public methods.

For example, a protocol can require every record ID to contain exactly
16 bytes. This reusable provider checks a borrowed view without allocation.

```rust
struct ExactBytes<const N: usize>;

impl<const N: usize> sety::Validate<[u8]> for ExactBytes<N> {
    type Error = sety::Error;

    fn validate(bytes: &[u8]) -> Result<(), Self::Error> {
        if bytes.len() == N {
            Ok(())
        } else {
            Err(sety::Error::InvalidValue)
        }
    }
}

#[sety::byte_string(validate_as = ExactBytes<16>)]
struct RecordId([u8]);

fn main() {
    assert!(RecordId::try_from_bytes(&[0; 16]).is_ok());
    assert!(RecordId::try_from_bytes(&[0; 15]).is_err());
}
```

## Check a record key

<!-- test-features: alloc -->

This owner family needs `alloc`. Enable it with `cargo add sety --features alloc`.

```rust
fn validate_key(key: &[u8]) -> Result<(), sety::Error> {
    if key.is_empty() || key.contains(&0) {
        Err(sety::Error::InvalidValue)
    } else {
        Ok(())
    }
}

#[sety::byte_string(validate = validate_key)]
struct RecordKey<S: ?Sized = Vec<u8>>(S);
type KeyRef = RecordKey<[u8]>;

fn main() {
    let key = RecordKey::try_new(vec![0xff, 42]).unwrap();
    let query = KeyRef::try_from_bytes(&[0xff, 42]).unwrap();
    assert!(key.as_view() == query);
    assert!(KeyRef::try_from_bytes(b"bad\0key").is_err());
}
```

A checked declaration replaces the raw constructors with `try_from_str`
or `try_from_bytes` on the view, `try_new` on the canonical owner, and
`try_from_storage` on family owners. Each checks the complete input once
and returns the validator's error unchanged. A borrowed check keeps the
same slice. An owning check consumes the storage even on failure.

A standalone checked view needs no allocator. If you must retain the
input after a failure, check a borrowed view before deciding what to
do with the owner.

## Choose storage

You can bring your own storage without registering it with sety. Text
requires `AsRef<str>`. Bytes require `AsRef<[u8]>`. Fixed and default
owners also need `From<String>` or `From<Vec<u8>>` respectively, preserving
the full contents for `ToOwned`.

| Need | Text | Bytes |
| --- | --- | --- |
| Growable allocation | `String` | `Vec<u8>` |
| Compact allocation | `Box<str>` | `Box<[u8]>` |
| Shared contents | `Rc<str>` or `Arc<str>` | `Rc<[u8]>` or `Arc<[u8]>` |
| Retain a buffer slice | `bytestring::ByteString` | `bytes::Bytes` |
| Byte-oriented string tools | Use the UTF-8 view | `bstr::BString` |

The application supplies third-party dependencies. A family can also
hold a borrowed `&str` or `&[u8]` as an alternate member. Retaining a
small slice of a shared allocation can keep the whole buffer alive.
Copy through the view when that cost matters more than sharing.

## Keep validated contents stable

**The storage must expose the same complete validated bytes throughout
ownership.** `AsRef` alone cannot guarantee this. A move may change
the address. Shared access, another handle, or repeated calls to
`as_storage` must never change the contents. Cloning must preserve
them, and replacement must reproduce the source contents.

The declaration author is responsible for default and fixed storage.
The caller selecting alternate storage is responsible for that choice.
Document this obligation in generic APIs that accept caller-selected
storage. If a backend can switch buffers, validate a single borrowed
slice or copy it into stable storage first.

A violation is a logic error. It can invalidate a domain value or make
a collection key unreachable. Even unvalidated keys must stay stable
while in a collection.

# Text and byte strings

Use `#[sety::text]` for a role carried by UTF-8 text, such as a topic name.
Use `#[sety::byte_string]` when arbitrary bytes are meaningful, such as a
database key. Each declaration gives you a distinct type. Choose how to
store it separately from how readers borrow it.

## Borrow a view

You can wrap an existing slice without an allocator. The resulting
**view** is an unsized type that you normally pass by reference.

```rust
#[sety::text]
struct TopicName(str);

#[sety::byte_string]
struct LookupKey([u8]);

let topic = TopicName::from_str("café");
let key = LookupKey::from_bytes(b"\xff\x00");
assert_eq!(topic.byte_count().raw(), 5);
assert_eq!(key.as_bytes(), &[255, 0]);
```

`as_str` or `as_bytes` returns the original contents. `byte_count` returns
`Quantity<Byte, usize>`, so the accented letter above takes two bytes.
`is_empty` checks for zero bytes. The view constructors and accessors
shown here work in stable constants. To enforce a content rule,
use a [validator](validation.md). For a substring, check both the
offsets and the [UTF-8 boundaries](slicing-text.md).

## Give the view one owner

<!-- test-features: alloc -->

Enable `alloc` for owned declarations.

```sh
cargo add sety --features alloc
```

A fixed owner stores exactly the field you choose. `view` names a new
sibling type with the same visibility.

```rust
#[sety::text(view = TopicRef)]
struct Topic(String);

fn is_system(topic: &TopicRef) -> bool {
    topic.as_str().starts_with("system/")
}

let topic = Topic::new("system/status".to_owned());
assert!(is_system(&topic));
assert!(is_system(TopicRef::from_str("system/events")));
```

An owner dereferences to its typed view. `as_view` makes that borrow
explicit. `as_storage` borrows the actual storage and `into_storage`
returns it by move. Use `new` and `as_storage` in constants. Borrowing
a view from an owner and extracting storage by value happen at runtime.

## Support several owners

A family declares one parameter with `?Sized` and a default owner.
Its unsized member is the view. Give it a short alias if convenient.

```rust
use std::collections::HashMap;

#[sety::byte_string]
struct RecordKey<S: ?Sized = Vec<u8>>(S);
type KeyRef = RecordKey<[u8]>;

let mut offsets = HashMap::new();
let key = RecordKey::new(vec![0xff, 2]);
offsets.insert(key, 4096_u64);

let query = KeyRef::from_bytes(&[0xff, 2]);
assert_eq!(offsets.get(query), Some(&4096));
let compact = RecordKey::from_storage(Box::<[u8]>::from([0xff, 2]));
assert!(compact.as_view() == query);
```

`new` takes the default storage. `from_storage` selects any suitable
sized member and can also be used in constants. A text family uses `Topic<S: ?Sized = String>` and `Topic<str>`
in the same way. The example's hash map belongs to the application.
The declarations themselves work with `alloc`.

## Borrow, compare and copy

Owners implement `Deref` and `Borrow` for their view. Owners and views
both implement `AsRef` for that view. Automatic comparison, ordering
and hashing use the complete contents, so a map can look up an owned
key using a borrowed view. Compare different storage types through the
view. `traits = explicit` leaves these traits and cloning to you. Keep
the same equality and hashing on both sides of `Borrow`.

`owner.clone()` follows the storage's clone behavior. A fixed owner needs
cloneable storage for automatic traits. `owner.as_view().to_owned()`
copies into the default or fixed owner. `Cow<'a, KeyRef>` uses that same
owner. A standalone view has no generated owner. Supply your own
`Display` and `Debug` where appropriate. There is no generated mutable
access to the raw contents.

For generic readers, `sety::value::Text` and `sety::value::ByteString`
supply `as_view` and two associated types. `View` is the unsized view.
`Domain` is the default owner, fixed owner or standalone view.

See [storage requirements](validation.md#choose-storage) for shared
buffers and third-party backends.

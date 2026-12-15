fn valid(_: &str) -> Result<(), sety::Error> {
    Ok(())
}

#[sety::text(validate=valid)]
pub struct Key<S: ?Sized = String>(S);

#[sety::text]
pub struct Other(str);

fn ok(x: &str) -> &Key<str> {
    Key::try_from_str(x).unwrap()
}

// reject: private
fn bad() -> Key {
    Key(String::new())
}

// reject: private
fn bad(x: &Key) -> &str {
    &x.0
}

// reject: private
fn bad(x: &Key<str>) {
    let _ = x.0.len();
}

// reject: from_str
fn bad(x: &str) {
    let _ = Key::from_str(x);
}

// reject: as_mut_str
fn bad(x: &mut Key) {
    x.as_mut_str().clear();
}

// reject: E0308
fn bad(x: &Key) -> &Other {
    x.as_ref()
}

// reject: as_str
fn bad(x: &Key<dyn AsRef<str>>) -> &str {
    x.as_str()
}

// reject: derive
#[sety::text(validate=valid)]
#[derive(Default)]
struct Bad(str);

// reject: choose one
#[sety::text(validate=valid,validate_as=Self)]
struct Bad(str);

// reject: validate_error
#[sety::text(validate_error=sety::Error)]
struct Bad(str);

units::type_set!(pub Wire = [u64, u32]);

#[units::quantity(unit = Tick, repr = Local, crate_path = units)]
pub struct Count<T = u32>(T);

units::type_set!(Local = [u32, u64]);

#[units::unit(crate_path = units)]
pub struct Tick;

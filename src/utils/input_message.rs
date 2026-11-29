#[macro_export]
macro_rules! imsg {
    ($message: literal $(,)?) => {
        ::std::print!($message);
        ::std::io::Write::flush(&mut ::std::io::stdout()).unwrap();
    };
}

#[macro_export]
macro_rules! dmsg {
    ($message: literal $(,)?) => {
        ::std::println!($message);
        ::std::io::Write::flush(&mut ::std::io::stdout()).unwrap();
    };
}

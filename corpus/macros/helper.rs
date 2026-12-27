#[macro_export]
macro_rules! ext_body {
    ($x:expr) => {{
        let _ = $x.unwrap();
        println!("p");
        if false {
            panic!("boom");
        }
    }};
}
#[macro_export]
macro_rules! ext_pass {
    ($($t:tt)*) => {{ $($t)* }};
}
#[macro_export]
macro_rules! chain_end {
    () => {
        if false {
            panic!("deep");
        }
    };
}
#[macro_export]
macro_rules! chain_middle {
    () => {
        $crate::chain_end!()
    };
}
#[macro_export]
macro_rules! calm_end {
    () => {
        let _ = 1;
    };
}
#[macro_export]
macro_rules! calm_middle {
    () => {
        $crate::calm_end!()
    };
}

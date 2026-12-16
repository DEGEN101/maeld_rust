#[macro_export]
macro_rules! boxed {
    ($e:expr) => {
        Box::new($e)
    };
}

#[macro_export]
macro_rules! fml_vec {
    ( $( $element:expr),* $(,)? ) => {
        {
            let mut v = Vec::new();
            $(
                v.push($crate::boxed!($element));
            )*
            v
        }
    };
}

pub(crate) use {boxed, fml_vec};

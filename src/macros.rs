#[macro_export]
macro_rules! rgetoret {
    ($result: expr) => {
        match $result {
            Ok(value) => value,
            Err(err) => return Result::Err(err),
        }
    };
}

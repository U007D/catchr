mod custom_assertion {
    macro_rules! assert {
        ($condition:expr) => {{
            std::assert!($condition);
            "custom assert"
        }};
    }

    pub(super) use assert;
}

mod imported_assertion {
    use super::custom_assertion::assert;

    catchr::describe! {
        section "imported assertion" {
            given "nested sections" {
                then "the caller's import takes precedence" {
                    let result = assert!(true);
                    assert_eq!(result, "custom assert");
                }
            }
        }
    }
}

catchr::describe! {
    section "no assertion import" {
        then "the prelude assertion is available" {
            assert!(true);
        }
    }
}

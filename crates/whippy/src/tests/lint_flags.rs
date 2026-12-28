use super::{OPTIONS, OsStr, OsString, parse};

#[test]
fn levels_accept_all_four_spellings_without_eating_the_root() -> Result<(), crate::SetupError> {
    for (short, long, level) in OPTIONS {
        for flag in [
            short.to_owned(),
            long.to_owned(),
            format!("{short}unsafe-code"),
            format!("{long}=unsafe-code"),
        ] {
            let mut words = Vec::new();
            if flag == short || flag == long {
                words.push(OsString::from("unsafe-code"));
            }
            words.push(OsString::from("root"));
            let mut rest = words.iter();
            assert_eq!(
                parse(OsStr::new(&flag), &mut rest)?,
                Some((level, "unsafe-code"))
            );
            assert_eq!(
                rest.next().map(OsString::as_os_str),
                Some(OsStr::new("root"))
            );
        }
    }
    Ok(())
}

#[test]
fn missing_or_malformed_names_fail() {
    for flag in [
        "-W",
        "-W-thing",
        "--allow=",
        "-Fclippy:",
        "-D::unused",
        "--deny=a b",
    ] {
        assert!(parse(OsStr::new(flag), &mut std::iter::empty()).is_err());
    }
}

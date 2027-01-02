#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

    use super::scan;
    use whippy_lint_api::{Request, Status};

    const FACTS: &str = r#"{"attributes":[],"auxiliary":{"files":{"policy.txt":"approved"},"directories":{"rules":["zeta","alpha"]}}}"#;

    fn request(rule: u32, options: &str, facts: &str) -> Request<'_> {
        Request {
            rule,
            path: "src/lib.rs".into(),
            source: "x".into(),
            options: options.into(),
            facts: facts.into(),
        }
    }

    #[test]
    fn plain_rule_emits_first_byte_without_auxiliary_data() {
        let output = scan(request(0, "", "{}" )).unwrap();
        assert_eq!(output.len(), 1);
        assert_eq!(output.first().unwrap().start, 0);
        assert_eq!(output.first().unwrap().end, 1);
        assert_eq!(output.first().unwrap().message, "plain");
        assert!(output.first().unwrap().replacement.is_empty());
    }

    #[test]
    fn policy_and_shared_rules_read_supplied_auxiliary_facts() {
        for rule in [1, 2] {
            let output = scan(request(rule, "", FACTS)).unwrap();
            assert_eq!(output.first().unwrap().message, "approved|alpha,zeta");
            assert_eq!(output.first().unwrap().fix, whippy_lint_api::Fix::None);
        }
    }

    #[test]
    fn policy_option_selects_a_declared_file_and_bad_facts_fail_closed() {
        let facts = r#"{"auxiliary":{"files":{"custom.txt":"reviewed"},"directories":{"rules":["b","a"]}}}"#;
        let output = scan(request(1, "custom.txt", facts)).unwrap();
        assert_eq!(output.first().unwrap().message, "reviewed|a,b");
        assert_eq!(scan(request(1, "missing.txt", facts)), Err(Status::Invalid));
        assert_eq!(scan(request(1, "", "not json")), Err(Status::Invalid));
        assert_eq!(scan(request(1, "", r#"{"auxiliary":{}}"#)), Err(Status::Invalid));
    }
}

use crate::action::Action;

/// Score a query against an action. Returns None if there is no match.
pub fn score(query: &str, action: &dyn Action) -> Option<f32> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Some(0.0 + action.bias());
    }
    let mut best = 0.0f32;
    let mut matched = false;

    let mut consider = |text: &str, weight: f32| {
        let t = text.to_lowercase();
        if t == q {
            best = best.max(100.0 * weight);
            matched = true;
        } else if t.starts_with(&q) {
            best = best.max(60.0 * weight);
            matched = true;
        } else if let Some(s) = subsequence_score(&q, &t) {
            best = best.max(s * weight);
            matched = true;
        }
    };

    consider(action.id(), 1.0);
    consider(action.name(), 1.0);
    for alias in action.aliases() {
        consider(alias, 0.9);
    }
    for tag in action.tags() {
        consider(tag, 0.6);
    }

    if matched {
        Some(best + action.bias())
    } else {
        None
    }
}

/// Subsequence match with a small bonus for consecutive matches.
fn subsequence_score(q: &str, t: &str) -> Option<f32> {
    let mut qi = q.chars().peekable();
    let mut score = 0.0f32;
    let mut consecutive = 0usize;
    let mut last_matched = false;
    for c in t.chars() {
        if qi.peek() == Some(&c) {
            qi.next();
            consecutive += 1;
            score += 10.0 + consecutive as f32;
            last_matched = true;
        } else {
            consecutive = 0;
            last_matched = false;
        }
    }
    if qi.peek().is_none() {
        let _ = last_matched;
        Some(score)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::ActionOutput;

    struct Dummy;
    impl Action for Dummy {
        fn id(&self) -> &'static str {
            "json-format"
        }
        fn name(&self) -> &'static str {
            "Format JSON"
        }
        fn description(&self) -> &'static str {
            ""
        }
        fn category(&self) -> &'static str {
            "json"
        }
        fn tags(&self) -> &'static [&'static str] {
            &["json", "format"]
        }
        fn aliases(&self) -> &'static [&'static str] {
            &["pretty"]
        }
        fn run(&self, _i: &str, _p: &crate::Params) -> Result<ActionOutput, crate::ActionError> {
            Ok(ActionOutput::new(""))
        }
    }

    #[test]
    fn exact_match_beats_subsequence() {
        let d = Dummy;
        let exact = score("json-format", &d).unwrap();
        let sub = score("fmt", &d).unwrap();
        assert!(exact > sub);
    }

    #[test]
    fn no_match_returns_none() {
        let d = Dummy;
        assert!(score("zzzzzz", &d).is_none());
    }
}

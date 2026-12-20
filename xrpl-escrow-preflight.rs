// xrpl-escrow-preflight — community dev-support checker for EscrowCreate
// field combinations, built from the live EscrowCreate reference page
// (xrpl.org, read 2026-12-17): the five-row combination table, the
// Ripple Epoch definition of FinishAfter/CancelAfter, and the token
// escrow permission notes (TokenEscrow amendment, enabled 2026-02-12
// per the page's own known-amendments note).
//
// It checks the combination table only, plus two plain warnings that
// follow from the field definitions (an expiration at or before the
// release time leaves no window to finish; a conditional escrow's
// condition can only be fulfilled before CancelAfter). It makes NO
// claim about server acceptance beyond the published table: balance,
// trust-line flags, authorization and freeze state are server-side
// (tecNO_PERMISSION / tecNO_AUTH / tecUNFUNDED / tecFROZEN on the page)
// and are named as unchecked, never as passed.
//
// Input: key=value lines on stdin or as arguments:
//   finish_after=<ripple-epoch seconds|none>
//   cancel_after=<ripple-epoch seconds|none>
//   condition=yes|no
//   amount=xrp|token
// Output: one verdict line, notes, and the UTC rendering of any times.
// `xrpl-escrow-preflight --test` runs the embedded test suite.

const RIPPLE_EPOCH_UNIX: i64 = 946_684_800; // 2000-01-01T00:00:00Z

fn civil(unix: i64) -> String {
    // days-from-epoch -> y/m/d (Howard Hinnant's algorithm), plus h:m:s.
    let days = unix.div_euclid(86_400);
    let secs = unix.rem_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        y, m, d,
        secs / 3600, (secs % 3600) / 60, secs % 60
    )
}

struct Case {
    finish: Option<i64>,
    cancel: Option<i64>,
    condition: bool,
    token: bool,
}

fn verdict(c: &Case) -> (bool, &'static str, Vec<String>) {
    let mut notes: Vec<String> = Vec::new();
    // The published table: exactly five combinations are listed.
    let (allowed, name) = match (c.finish.is_some(), c.condition, c.cancel.is_some()) {
        (true, false, false) => (true, "Time-based (XRP only)"),
        (true, false, true) => (true, "Time-based with expiration"),
        (true, true, false) => (true, "Timed conditional (XRP only)"),
        (true, true, true) => (true, "Timed conditional with expiration"),
        (false, true, true) => (true, "Conditional with expiration"),
        (false, true, false) => (false, "Conditional with no expiration — not in the table"),
        (false, false, _) => (false, "Neither FinishAfter nor Condition — not in the table"),
    };
    if c.token && matches!(name, "Time-based (XRP only)" | "Timed conditional (XRP only)") {
        notes.push(format!(
            "table row '{}' is marked XRP only; a token amount does not use this row",
            name
        ));
        return (false, name, notes);
    }
    if let (Some(f), Some(x)) = (c.finish, c.cancel) {
        if x <= f {
            notes.push(
                "warning: CancelAfter is at or before FinishAfter, so there is no window \
                 in which the escrow can be finished before it expires"
                    .into(),
            );
        }
    }
    if c.condition && c.cancel.is_none() && allowed {
        notes.push(
            "note: with no CancelAfter this row is the timed-conditional row; the \
             condition alone never expires the escrow"
                .into(),
        );
    }
    if c.token {
        notes.push(
            "unchecked (server-side, from the reference page): trust-line tokens need the \
             issuer's Allow Trust Line Locking flag; MPTs need Can Escrow + Can Transfer; \
             authorized tokens need both sides pre-authorized (tecNO_PERMISSION / tecNO_AUTH)"
                .into(),
        );
    }
    notes.push(
        "unchecked: balance, account state and all other transaction fields are not \
         covered by the combination table"
            .into(),
    );
    (allowed, name, notes)
}

fn run(c: &Case) -> String {
    let mut out = String::new();
    let (allowed, name, notes) = verdict(c);
    out.push_str(&format!(
        "verdict: {}\ncombination: {}\n",
        if allowed { "IN TABLE" } else { "NOT IN TABLE" },
        name
    ));
    if let Some(f) = c.finish {
        out.push_str(&format!("finish_after: {} = {}\n", f, civil(f + RIPPLE_EPOCH_UNIX)));
    }
    if let Some(x) = c.cancel {
        out.push_str(&format!("cancel_after: {} = {}\n", x, civil(x + RIPPLE_EPOCH_UNIX)));
    }
    for n in notes {
        out.push_str(&format!("{}\n", n));
    }
    out
}

fn parse(args: &[String]) -> Result<Case, String> {
    let mut c = Case { finish: None, cancel: None, condition: false, token: false };
    for a in args {
        let (k, v) = a.split_once('=').ok_or(format!("expected key=value, got '{}'", a))?;
        match k {
            "finish_after" if v != "none" => {
                c.finish = Some(v.parse().map_err(|_| format!("bad finish_after '{}'", v))?)
            }
            "cancel_after" if v != "none" => {
                c.cancel = Some(v.parse().map_err(|_| format!("bad cancel_after '{}'", v))?)
            }
            "finish_after" | "cancel_after" => {}
            "condition" => c.condition = v == "yes",
            "amount" => c.token = v == "token",
            _ => return Err(format!("unknown key '{}'", k)),
        }
    }
    Ok(c)
}

fn test() {
    // All 8 presence combinations against the published 5-row table.
    let table = [
        (false, false, false, false), (false, false, true, false),
        (false, true, false, false), (false, true, true, true),
        (true, false, false, true), (true, false, true, true),
        (true, true, false, true), (true, true, true, true),
    ];
    for (f, cond, x, want) in table {
        let c = Case {
            finish: if f { Some(100) } else { None },
            cancel: if x { Some(200) } else { None },
            condition: cond, token: false,
        };
        assert_eq!(verdict(&c).0, want, "combo f={} cond={} x={}", f, cond, x);
    }
    // Token amount on an XRP-only row is refused by this checker.
    let c = Case { finish: Some(100), cancel: None, condition: false, token: true };
    assert!(!verdict(&c).0);
    // Token amount on a non-XRP-only row stays in table, with the flag note.
    let c = Case { finish: Some(100), cancel: Some(200), condition: false, token: true };
    let (ok, _, notes) = verdict(&c);
    assert!(ok && notes.iter().any(|n| n.contains("Allow Trust Line Locking")));
    // Ordering warning: expiration before release.
    let c = Case { finish: Some(300), cancel: Some(200), condition: false, token: false };
    assert!(verdict(&c).2.iter().any(|n| n.contains("no window")));
    // Ripple Epoch conversion: 0 = 2000-01-01; the docs-page example
    // FinishAfter 533171558 -> 946684800 + 533171558 = 1479856358,
    // cross-checked with `date -u -d @1479856358` = 2016-11-22T23:12:38Z.
    assert_eq!(civil(RIPPLE_EPOCH_UNIX), "2000-01-01T00:00:00Z");
    assert_eq!(civil(1_479_856_358), "2016-11-22T23:12:38Z");
    println!("xrpl-escrow-preflight: all tests passed (8/8 table, token rows, warning, epoch)");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--test") {
        test();
        return;
    }
    let mut lines = args.clone();
    if lines.is_empty() {
        use std::io::Read;
        let mut buf = String::new();
        std::io::stdin().read_to_string(&mut buf).unwrap();
        lines = buf.split_whitespace().map(|s| s.to_string()).collect();
    }
    match parse(&lines) {
        Ok(c) => print!("{}", run(&c)),
        Err(e) => {
            eprintln!("error: {}", e);
            std::process::exit(2);
        }
    }
}

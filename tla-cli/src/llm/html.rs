use std::fmt::Write as _;

use super::parse::Digest;

pub fn render_html(digest: &Digest) -> String {
    let tone = if digest.proof {
        ("ok", "#0f766e", "#f0fdfa")
    } else if digest.what_code == "PAUSED_CHECKPOINT"
        || digest.what_code == "LIMIT_STOPPED"
        || digest.what_code == "CLIENT_STOPPED"
    {
        ("warn", "#b45309", "#fffbeb")
    } else {
        ("err", "#b91c1c", "#fef2f2")
    };
    let proof_label = if digest.proof {
        "EXHAUSTIVE PROOF: YES"
    } else {
        "EXHAUSTIVE PROOF: NO"
    };
    let mut html = String::new();
    let _ = write!(
        html,
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
<title>tlc-rs Report - {}</title>\
<style>\
body{{font-family:ui-sans-serif,system-ui,-apple-system,sans-serif;margin:0;background:#0f172a;color:#e2e8f0;line-height:1.5}}\
main{{max-width:1040px;margin:0 auto;padding:28px 20px}}\
.banner{{border-left:6px solid {};background:{};color:#0f172a;padding:18px 20px;border-radius:10px;margin-bottom:20px}}\
.badges{{display:flex;gap:10px;flex-wrap:wrap;margin-bottom:8px;font-size:12px;font-weight:700}}\
.badge{{padding:3px 10px;border-radius:999px;background:#1e293b;color:#f8fafc}}\
.grid{{display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:12px;margin-bottom:20px}}\
.card{{background:#1e293b;border:1px solid #334155;border-radius:10px;padding:14px}}\
.card h3{{margin:0 0 6px;font-size:11px;letter-spacing:.08em;color:#94a3b8;text-transform:uppercase}}\
.card p{{margin:0;font-size:15px;font-weight:600;word-break:break-word}}\
.warnbox{{background:#451a03;border:1px solid #d97706;color:#fde68a;padding:12px 16px;border-radius:8px;margin-bottom:20px}}\
.cmd{{background:#020617;border:1px solid #334155;padding:12px 14px;border-radius:8px;font-family:ui-monospace,monospace;font-size:13px;overflow-x:auto;margin-bottom:22px}}\
.step{{background:#1e293b;border:1px solid #334155;border-radius:10px;padding:14px;margin-bottom:10px}}\
.step.lasso{{border-color:#f59e0b;box-shadow:0 0 0 1px #f59e0b}}\
.step-head{{display:flex;justify-content:space-between;gap:12px;margin-bottom:8px;font-size:13px}}\
.mono{{font-family:ui-monospace,monospace}}\
.kv{{display:grid;grid-template-columns:180px 1fr;gap:6px 12px;font-family:ui-monospace,monospace;font-size:13px}}\
.k{{color:#38bdf8}}.v{{color:#f8fafc;word-break:break-word}}\
</style></head><body><main>",
        esc(&digest.where_spec),
        tone.1,
        tone.2
    );
    let _ = write!(
        html,
        "<section class=\"banner\"><div class=\"badges\">\
<span class=\"badge\">{}</span><span class=\"badge\">EXIT {}</span><span class=\"badge\">{}</span>\
</div><h1 style=\"margin:0 0 6px;font-size:20px\">{}</h1><p style=\"margin:0\">{}</p></section>",
        esc(digest.what_code),
        digest.exit,
        proof_label,
        esc(digest.what_text),
        esc(&digest.why_text)
    );
    if !digest.dead_actions.is_empty() {
        let _ = write!(
            html,
            "<div class=\"warnbox\"><strong>Vacuity Warning:</strong> {} action(s) generated 0 states: <span class=\"mono\">{}</span></div>",
            digest.dead_actions.len(),
            esc(&digest.dead_actions.join(", "))
        );
    }
    let _ = write!(
        html,
        "<section class=\"grid\">\
<div class=\"card\"><h3>Where</h3><p class=\"mono\">{}</p><p style=\"font-size:12px;color:#94a3b8\">cfg: {} | stage: {}</p></div>\
<div class=\"card\"><h3>States (Distinct / Gen)</h3><p class=\"mono\">{} / {}</p><p style=\"font-size:12px;color:#94a3b8\">queue: {} | depth: {}</p></div>\
<div class=\"card\"><h3>Runtime &amp; Memory</h3><p class=\"mono\">{} ms | {} MiB</p><p style=\"font-size:12px;color:#94a3b8\">workers: {} | fp_coll: {}</p></div>\
<div class=\"card\"><h3>Who (Primary Actor)</h3><p class=\"mono\">{}</p><p style=\"font-size:12px;color:#94a3b8\">changed: {}</p></div>\
</section>",
        esc(&digest.where_spec),
        esc(&digest.where_cfg),
        esc(digest.stage),
        digest.distinct,
        digest.generated,
        digest.queue,
        digest.depth,
        digest.elapsed_ms,
        digest.ram_mib,
        digest.workers,
        esc(&digest.fp_collision),
        esc(&digest.who_action),
        esc(&if digest.changed_vars.is_empty() {
            "-".to_string()
        } else {
            digest.changed_vars.join(", ")
        })
    );
    let _ = write!(html, "<div class=\"cmd\">{}</div>", esc(&digest.how_text));
    if !digest.steps.is_empty() {
        let _ = write!(
            html,
            "<h2 style=\"font-size:16px;margin:0 0 12px\">Counterexample Delta Timeline ({} steps)</h2>",
            digest.steps.len()
        );
        for step in &digest.steps {
            let is_lasso = digest.lasso_step == Some(step.number);
            let cls = if is_lasso { "step lasso" } else { "step" };
            let lasso_tag = if is_lasso { " [LASSO LOOP START]" } else { "" };
            let _ = write!(
                html,
                "<div class=\"{cls}\"><div class=\"step-head\"><strong>Step {} — {}{}</strong><span class=\"mono\" style=\"color:#94a3b8\">{}</span></div><div class=\"kv\">",
                step.number,
                esc(&step.action),
                lasso_tag,
                esc(&step.span)
            );
            if step.changes.is_empty() {
                let _ = write!(
                    html,
                    "<span class=\"k\">&lt;stutter&gt;</span><span class=\"v\">No variable changed in this transition.</span>"
                );
            } else {
                for (k, v) in &step.changes {
                    let _ = write!(
                        html,
                        "<span class=\"k\">{}</span><span class=\"v\">{}</span>",
                        esc(k),
                        esc(v)
                    );
                }
            }
            let _ = write!(html, "</div></div>");
        }
    }
    let _ = writeln!(html, "</main></body></html>");
    html
}

fn esc(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

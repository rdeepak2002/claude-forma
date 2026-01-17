use ammonia::Builder;
use std::collections::HashSet;

/// Wrap custom HTML from Claude in a safe template with submit helpers
pub fn wrap_custom_html(title: &str, custom_html: &str) -> String {
    // Sanitize the custom HTML to prevent XSS
    let allowed_tags: HashSet<&str> = [
        "div", "span", "p", "h1", "h2", "h3", "h4", "h5", "h6", "ul", "ol", "li", "table", "tr",
        "td", "th", "thead", "tbody", "form", "input", "textarea", "select", "option", "button",
        "label", "a", "img", "br", "hr", "strong", "em", "b", "i", "u", "code", "pre", "header",
        "footer", "main", "section", "article", "nav", "fieldset", "legend", "details", "summary",
    ]
    .iter()
    .copied()
    .collect();

    let sanitized = Builder::default()
        .tags(allowed_tags)
        .add_generic_attributes(["class", "id", "style", "data-value", "data-id"])
        .add_tag_attributes(
            "input",
            [
                "type",
                "name",
                "value",
                "placeholder",
                "required",
                "checked",
                "disabled",
                "min",
                "max",
                "step",
            ],
        )
        .add_tag_attributes(
            "textarea",
            [
                "name",
                "placeholder",
                "rows",
                "cols",
                "required",
                "disabled",
            ],
        )
        .add_tag_attributes("select", ["name", "required", "disabled", "multiple"])
        .add_tag_attributes("option", ["value", "selected", "disabled"])
        .add_tag_attributes("button", ["type", "disabled"])
        .add_tag_attributes("form", ["action", "method"])
        .add_tag_attributes("a", ["href", "target"])
        .add_tag_attributes("img", ["src", "alt", "width", "height"])
        .add_tag_attributes("label", ["for"])
        .add_tag_attributes("td", ["colspan", "rowspan"])
        .add_tag_attributes("th", ["colspan", "rowspan", "scope"])
        .clean(custom_html)
        .to_string();

    format!(
        r##"<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8">
    <title>{title}</title>
    <style>
        * {{ box-sizing: border-box; }}
        body {{
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
            margin: 0;
            padding: 0;
            background: #f5f5f5;
            min-height: 100vh;
        }}
        .cf-header {{
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            color: white;
            padding: 16px 24px;
            display: flex;
            justify-content: space-between;
            align-items: center;
        }}
        .cf-header h1 {{ margin: 0; font-size: 1.25rem; font-weight: 600; }}
        .cf-container {{
            max-width: 900px;
            margin: 24px auto;
            padding: 0 24px;
        }}
        .cf-content {{
            background: white;
            padding: 32px;
            border-radius: 12px;
            box-shadow: 0 4px 12px rgba(0,0,0,0.08);
        }}
        .cf-actions {{
            display: flex;
            justify-content: flex-end;
            gap: 12px;
            margin-top: 24px;
            padding-top: 24px;
            border-top: 1px solid #e5e5e5;
        }}
        .cf-btn {{
            padding: 10px 20px;
            border: none;
            border-radius: 6px;
            cursor: pointer;
            font-size: 14px;
            font-weight: 500;
            transition: all 0.2s;
        }}
        .cf-btn:hover {{ transform: translateY(-1px); }}
        .cf-btn-primary {{
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            color: white;
        }}
        .cf-btn-secondary {{
            background: #e9e9e9;
            color: #333;
        }}

        /* Basic form styling */
        input[type="text"], input[type="email"], input[type="number"],
        input[type="password"], input[type="url"], textarea, select {{
            width: 100%;
            padding: 10px 12px;
            margin: 8px 0 16px;
            border: 1px solid #ddd;
            border-radius: 6px;
            font-size: 14px;
            font-family: inherit;
        }}
        input:focus, textarea:focus, select:focus {{
            outline: none;
            border-color: #667eea;
            box-shadow: 0 0 0 3px rgba(102, 126, 234, 0.1);
        }}
        label {{
            display: block;
            font-weight: 500;
            color: #333;
            margin-bottom: 4px;
        }}
        button {{
            padding: 10px 20px;
            border: none;
            border-radius: 6px;
            cursor: pointer;
            font-size: 14px;
            background: #667eea;
            color: white;
        }}
        button:hover {{ background: #5a6fd6; }}

        /* Table styling */
        table {{
            width: 100%;
            border-collapse: collapse;
            margin: 16px 0;
        }}
        th, td {{
            padding: 12px;
            text-align: left;
            border-bottom: 1px solid #e5e5e5;
        }}
        th {{ background: #f9f9f9; font-weight: 600; }}
        tr:hover {{ background: #f5f5f5; }}
    </style>
</head>
<body>
    <div class="cf-header">
        <h1>{title}</h1>
    </div>

    <div class="cf-container">
        <div class="cf-content">
            {sanitized}
        </div>

        <div class="cf-actions">
            <button class="cf-btn cf-btn-secondary" onclick="claudeFormaCancel()">Cancel</button>
            <button class="cf-btn cf-btn-primary" onclick="claudeFormaSubmitForm()">Submit</button>
        </div>
    </div>

    <script>
        // Helper for custom forms to submit data
        window.claudeFormaSubmit = async function(data) {{
            try {{
                await fetch('/submit', {{
                    method: 'POST',
                    headers: {{ 'Content-Type': 'application/json' }},
                    body: JSON.stringify({{ custom_response: data }})
                }});
                window.close();
                document.body.innerHTML = '<div style="display:flex;justify-content:center;align-items:center;height:100vh;font-size:18px;color:#666;background:#f5f5f5;">✓ Submitted. You can close this tab.</div>';
            }} catch(e) {{
                console.error('Submit error:', e);
                alert('Failed to submit. Please try again.');
            }}
        }};

        window.claudeFormaCancel = async function() {{
            try {{
                await fetch('/cancel', {{ method: 'POST' }});
                window.close();
                document.body.innerHTML = '<div style="display:flex;justify-content:center;align-items:center;height:100vh;font-size:18px;color:#666;background:#f5f5f5;">Cancelled. You can close this tab.</div>';
            }} catch(e) {{
                console.error('Cancel error:', e);
            }}
        }};

        // Auto-collect form data and submit
        window.claudeFormaSubmitForm = function() {{
            const data = {{}};

            // Collect all form inputs
            document.querySelectorAll('input, textarea, select').forEach(el => {{
                if (el.name || el.id) {{
                    const key = el.name || el.id;
                    if (el.type === 'checkbox') {{
                        data[key] = el.checked;
                    }} else if (el.type === 'radio') {{
                        if (el.checked) data[key] = el.value;
                    }} else if (el.tagName === 'SELECT' && el.multiple) {{
                        data[key] = Array.from(el.selectedOptions).map(o => o.value);
                    }} else {{
                        data[key] = el.value;
                    }}
                }}
            }});

            claudeFormaSubmit(data);
        }};

        // Keyboard shortcuts
        document.addEventListener('keydown', (e) => {{
            if (e.key === 'Escape') {{
                claudeFormaCancel();
            }}
            if (e.key === 'Enter' && e.metaKey) {{
                claudeFormaSubmitForm();
            }}
        }});
    </script>
</body>
</html>"##,
        title = title,
        sanitized = sanitized
    )
}

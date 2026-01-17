/// Wrap custom HTML from Claude in a template with submit helpers
/// No sanitization - Claude has full control over the HTML content
pub fn wrap_custom_html(title: &str, custom_html: &str) -> String {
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
    </style>
</head>
<body>
    {custom_html}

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

        // Keyboard shortcuts
        document.addEventListener('keydown', (e) => {{
            if (e.key === 'Escape') {{
                claudeFormaCancel();
            }}
        }});
    </script>
</body>
</html>"##,
        title = title,
        custom_html = custom_html
    )
}

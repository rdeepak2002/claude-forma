use crate::mcp::tools::Comment;

/// Generate the plan editor HTML with embedded data
pub fn generate_html(title: &str, plan_content: &str, existing_comments: &[Comment]) -> String {
    let comments_json =
        serde_json::to_string(existing_comments).unwrap_or_else(|_| "[]".to_string());

    // Escape the plan content for safe embedding in HTML
    let escaped_content = html_escape(plan_content);

    format!(
        r##"<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8">
    <title>{title}</title>
    <style>
        * {{ box-sizing: border-box; margin: 0; padding: 0; }}
        body {{
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
            background: #f5f5f5;
            height: 100vh;
            display: flex;
            flex-direction: column;
        }}
        .header {{
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            color: white;
            padding: 16px 24px;
            display: flex;
            justify-content: space-between;
            align-items: center;
            flex-shrink: 0;
        }}
        .header h1 {{ font-size: 1.25rem; font-weight: 600; }}
        .header-actions {{ display: flex; gap: 12px; }}
        .btn {{
            padding: 10px 20px;
            border: none;
            border-radius: 6px;
            cursor: pointer;
            font-size: 14px;
            font-weight: 500;
            transition: all 0.2s;
        }}
        .btn:hover {{ transform: translateY(-1px); }}
        .btn-primary {{ background: white; color: #667eea; }}
        .btn-secondary {{ background: rgba(255,255,255,0.2); color: white; }}
        .btn-approve {{ background: #10b981; color: white; }}
        .btn-approve:hover {{ background: #059669; }}

        .main {{
            flex: 1;
            display: flex;
            overflow: hidden;
        }}

        .editor-container {{
            flex: 1;
            padding: 24px;
            overflow-y: auto;
        }}
        .editor {{
            background: white;
            border-radius: 12px;
            padding: 32px;
            min-height: calc(100% - 20px);
            box-shadow: 0 4px 12px rgba(0,0,0,0.08);
        }}
        .editor-content {{
            white-space: pre-wrap;
            font-family: 'SF Mono', Monaco, 'Consolas', monospace;
            font-size: 14px;
            line-height: 1.7;
            outline: none;
            min-height: 200px;
        }}

        .highlight {{
            background: linear-gradient(to bottom, #fff3cd 0%, #ffe69c 100%);
            border-bottom: 2px solid #ffc107;
            cursor: pointer;
            border-radius: 2px;
            padding: 0 2px;
            margin: 0 -2px;
        }}
        .highlight:hover {{ background: #ffe69c; }}
        .highlight.active {{ background: #ffd93d; }}

        .comments-sidebar {{
            width: 350px;
            background: white;
            border-left: 1px solid #e5e5e5;
            display: flex;
            flex-direction: column;
            flex-shrink: 0;
        }}
        .comments-header {{
            font-weight: 600;
            color: #333;
            padding: 20px;
            border-bottom: 1px solid #e5e5e5;
            display: flex;
            justify-content: space-between;
            align-items: center;
        }}
        .comment-count {{
            background: #667eea;
            color: white;
            padding: 2px 10px;
            border-radius: 12px;
            font-size: 13px;
        }}
        .comments-list {{
            flex: 1;
            overflow-y: auto;
            padding: 16px;
        }}

        .comment-card {{
            background: #f9f9f9;
            border-radius: 10px;
            padding: 16px;
            margin-bottom: 12px;
            cursor: pointer;
            transition: all 0.2s;
            border: 2px solid transparent;
        }}
        .comment-card:hover {{ background: #f0f0f0; border-color: #e0e0e0; }}
        .comment-card.active {{ background: #fff8e1; border-color: #ffc107; }}
        .comment-card.resolved {{ opacity: 0.6; }}

        .comment-quoted {{
            font-size: 12px;
            color: #666;
            background: #e9e9e9;
            padding: 8px 10px;
            border-radius: 6px;
            margin-bottom: 10px;
            font-style: italic;
            border-left: 3px solid #667eea;
        }}
        .comment-text {{
            font-size: 14px;
            color: #333;
            margin-bottom: 10px;
            line-height: 1.5;
        }}
        .comment-meta {{
            font-size: 11px;
            color: #999;
            display: flex;
            justify-content: space-between;
            align-items: center;
        }}
        .comment-actions {{
            display: flex;
            gap: 12px;
            margin-top: 10px;
            padding-top: 10px;
            border-top: 1px solid #e5e5e5;
        }}
        .comment-action {{
            font-size: 12px;
            color: #667eea;
            background: none;
            border: none;
            cursor: pointer;
            padding: 0;
        }}
        .comment-action:hover {{ text-decoration: underline; }}
        .comment-action.delete {{ color: #dc3545; }}

        .selection-tooltip {{
            position: fixed;
            background: #333;
            color: white;
            padding: 8px 14px;
            border-radius: 6px;
            font-size: 13px;
            cursor: pointer;
            z-index: 1000;
            display: none;
            box-shadow: 0 4px 12px rgba(0,0,0,0.2);
        }}
        .selection-tooltip:hover {{ background: #555; }}

        .add-comment-popup {{
            position: fixed;
            background: white;
            border-radius: 12px;
            box-shadow: 0 8px 30px rgba(0,0,0,0.2);
            padding: 16px;
            width: 300px;
            z-index: 1001;
            display: none;
        }}
        .popup-close {{
            position: absolute;
            top: 8px;
            right: 8px;
            width: 24px;
            height: 24px;
            border: none;
            background: #f0f0f0;
            border-radius: 50%;
            cursor: pointer;
            font-size: 14px;
            color: #666;
            display: flex;
            align-items: center;
            justify-content: center;
            transition: all 0.2s;
        }}
        .popup-close:hover {{ background: #e0e0e0; color: #333; }}
        .add-comment-popup textarea {{
            width: 100%;
            height: 100px;
            border: 1px solid #ddd;
            border-radius: 8px;
            padding: 12px;
            resize: none;
            font-family: inherit;
            font-size: 14px;
        }}
        .add-comment-popup textarea:focus {{ outline: none; border-color: #667eea; }}
        .add-comment-popup .popup-actions {{
            display: flex;
            justify-content: flex-end;
            gap: 10px;
            margin-top: 12px;
        }}
        .add-comment-popup .popup-actions .btn {{ padding: 8px 16px; }}

        .empty-state {{
            text-align: center;
            color: #999;
            padding: 40px 20px;
        }}
        .empty-state-icon {{ font-size: 48px; margin-bottom: 12px; }}
    </style>
</head>
<body>
    <div class="header">
        <h1>{title}</h1>
        <div class="header-actions">
            <button class="btn btn-secondary" onclick="handleCancel()">Cancel</button>
            <button class="btn btn-primary" onclick="handleSubmit()">Submit Feedback</button>
            <button class="btn btn-approve" onclick="handleApprove()">✓ Approve Plan</button>
        </div>
    </div>

    <div class="main">
        <div class="editor-container">
            <div class="editor">
                <div class="editor-content" contenteditable="true" id="planContent">{escaped_content}</div>
            </div>
        </div>

        <div class="comments-sidebar">
            <div class="comments-header">
                <span>Comments</span>
                <span class="comment-count" id="commentCount">0</span>
            </div>
            <div class="comments-list" id="commentsList">
                <div class="empty-state" id="emptyState">
                    <div class="empty-state-icon">💬</div>
                    <div>Select text to add comments</div>
                </div>
            </div>
        </div>
    </div>

    <div class="selection-tooltip" id="selectionTooltip">+ Add Comment</div>

    <div class="add-comment-popup" id="addCommentPopup">
        <button class="popup-close" onclick="cancelAddComment()" title="Close">✕</button>
        <textarea id="newCommentText" placeholder="Write your comment..."></textarea>
        <div class="popup-actions">
            <button class="btn btn-secondary" onclick="cancelAddComment()">Cancel</button>
            <button class="btn btn-primary" onclick="saveComment()">Add Comment</button>
        </div>
    </div>

    <script>
        let comments = {comments_json};
        let pendingSelection = null;
        const originalCommentIds = new Set(comments.map(c => c.id));

        const planContent = document.getElementById('planContent');
        const commentsList = document.getElementById('commentsList');
        const emptyState = document.getElementById('emptyState');
        const selectionTooltip = document.getElementById('selectionTooltip');
        const addCommentPopup = document.getElementById('addCommentPopup');
        const newCommentText = document.getElementById('newCommentText');
        const commentCount = document.getElementById('commentCount');

        function renderComments() {{
            if (comments.length === 0) {{
                emptyState.style.display = 'block';
                commentsList.innerHTML = '';
                commentsList.appendChild(emptyState);
            }} else {{
                emptyState.style.display = 'none';
                commentsList.innerHTML = comments.map(c => `
                    <div class="comment-card ${{c.resolved ? 'resolved' : ''}}" data-id="${{c.id}}" onclick="focusComment('${{c.id}}')">
                        <div class="comment-quoted">"${{escapeHtml(truncate(c.highlighted_text, 80))}}"</div>
                        <div class="comment-text">${{escapeHtml(c.comment_text)}}</div>
                        <div class="comment-meta">
                            <span>${{c.author || 'User'}}</span>
                            <span>${{formatTime(c.timestamp)}}</span>
                        </div>
                        <div class="comment-actions">
                            <button class="comment-action" onclick="event.stopPropagation(); toggleResolve('${{c.id}}')">
                                ${{c.resolved ? '↩ Reopen' : '✓ Resolve'}}
                            </button>
                            <button class="comment-action delete" onclick="event.stopPropagation(); deleteComment('${{c.id}}')">
                                Delete
                            </button>
                        </div>
                    </div>
                `).join('');
            }}
            commentCount.textContent = comments.length;
        }}

        function escapeHtml(text) {{
            const div = document.createElement('div');
            div.textContent = text;
            return div.innerHTML;
        }}

        function truncate(text, len) {{
            return text.length > len ? text.substring(0, len) + '...' : text;
        }}

        function formatTime(ts) {{
            try {{
                const d = new Date(ts);
                return d.toLocaleDateString() + ' ' + d.toLocaleTimeString([], {{hour: '2-digit', minute:'2-digit'}});
            }} catch {{ return ts; }}
        }}

        function generateId() {{
            return 'comment_' + Date.now() + '_' + Math.random().toString(36).substr(2, 9);
        }}

        // Selection handling
        document.addEventListener('mouseup', (e) => {{
            setTimeout(() => {{
                const selection = window.getSelection();
                const selectedText = selection.toString().trim();

                if (selectedText && planContent.contains(selection.anchorNode) && !addCommentPopup.contains(e.target)) {{
                    const range = selection.getRangeAt(0);
                    const rect = range.getBoundingClientRect();

                    pendingSelection = {{
                        text: selectedText,
                        range: range.cloneRange()
                    }};

                    // Position tooltip, keeping it within viewport
                    let tooltipLeft = rect.left + rect.width/2 - 60;
                    let tooltipTop = rect.bottom + 8;

                    // If tooltip would go off bottom, show it above the selection
                    if (tooltipTop + 40 > window.innerHeight) {{
                        tooltipTop = rect.top - 44;
                    }}
                    // Keep within horizontal bounds
                    tooltipLeft = Math.max(10, Math.min(tooltipLeft, window.innerWidth - 130));

                    selectionTooltip.style.left = `${{tooltipLeft}}px`;
                    selectionTooltip.style.top = `${{tooltipTop}}px`;
                    selectionTooltip.style.display = 'block';
                }} else if (!selectionTooltip.contains(e.target) && !addCommentPopup.contains(e.target)) {{
                    selectionTooltip.style.display = 'none';
                }}
            }}, 10);
        }});

        selectionTooltip.addEventListener('click', () => {{
            if (pendingSelection) {{
                const rect = selectionTooltip.getBoundingClientRect();
                const popupHeight = 180; // approximate height of popup
                const popupWidth = 300;

                let popupLeft = Math.min(rect.left, window.innerWidth - popupWidth - 20);
                popupLeft = Math.max(10, popupLeft);

                let popupTop = rect.bottom + 8;
                // If popup would go off bottom, show it above the tooltip
                if (popupTop + popupHeight > window.innerHeight) {{
                    popupTop = rect.top - popupHeight - 8;
                    // If still off screen (at top), just position at top with some margin
                    if (popupTop < 10) {{
                        popupTop = 10;
                    }}
                }}

                addCommentPopup.style.left = `${{popupLeft}}px`;
                addCommentPopup.style.top = `${{popupTop}}px`;
                addCommentPopup.style.display = 'block';
                newCommentText.value = '';
                newCommentText.focus();
                selectionTooltip.style.display = 'none';
            }}
        }});

        function cancelAddComment() {{
            addCommentPopup.style.display = 'none';
            newCommentText.value = '';
            pendingSelection = null;
        }}

        function saveComment() {{
            if (!pendingSelection || !newCommentText.value.trim()) return;

            const newComment = {{
                id: generateId(),
                selection_start: 0,
                selection_end: 0,
                highlighted_text: pendingSelection.text,
                comment_text: newCommentText.value.trim(),
                author: 'User',
                timestamp: new Date().toISOString(),
                resolved: false
            }};

            comments.push(newComment);
            renderComments();
            cancelAddComment();
        }}

        function focusComment(id) {{
            document.querySelectorAll('.comment-card').forEach(el => {{
                el.classList.toggle('active', el.dataset.id === id);
            }});
        }}

        function toggleResolve(id) {{
            const comment = comments.find(c => c.id === id);
            if (comment) {{
                comment.resolved = !comment.resolved;
                renderComments();
            }}
        }}

        function deleteComment(id) {{
            comments = comments.filter(c => c.id !== id);
            renderComments();
        }}

        // Submit/Cancel
        async function handleSubmit() {{
            const responseData = {{
                edited_content: planContent.innerText,
                comments: comments.map(c => ({{
                    ...c,
                    is_new: !originalCommentIds.has(c.id)
                }}))
            }};

            try {{
                await fetch('/submit', {{
                    method: 'POST',
                    headers: {{ 'Content-Type': 'application/json' }},
                    body: JSON.stringify(responseData)
                }});
                window.close();
                document.body.innerHTML = '<div style="display:flex;justify-content:center;align-items:center;height:100vh;font-size:18px;color:#666;background:#f5f5f5;">✓ Feedback submitted. You can close this tab.</div>';
            }} catch (e) {{
                console.error('Submit error:', e);
                alert('Failed to submit. Please try again.');
            }}
        }}

        async function handleCancel() {{
            try {{
                await fetch('/cancel', {{ method: 'POST' }});
                window.close();
                document.body.innerHTML = '<div style="display:flex;justify-content:center;align-items:center;height:100vh;font-size:18px;color:#666;background:#f5f5f5;">Cancelled. You can close this tab.</div>';
            }} catch (e) {{
                console.error('Cancel error:', e);
            }}
        }}

        async function handleApprove() {{
            const responseData = {{
                approved: true,
                edited_content: planContent.innerText,
                comments: comments.map(c => ({{
                    ...c,
                    is_new: !originalCommentIds.has(c.id)
                }}))
            }};

            try {{
                await fetch('/submit', {{
                    method: 'POST',
                    headers: {{ 'Content-Type': 'application/json' }},
                    body: JSON.stringify(responseData)
                }});
                window.close();
                document.body.innerHTML = '<div style="display:flex;justify-content:center;align-items:center;height:100vh;font-size:18px;color:#666;background:#f5f5f5;">✓ Plan approved! You can close this tab.</div>';
            }} catch (e) {{
                console.error('Approve error:', e);
                alert('Failed to approve. Please try again.');
            }}
        }}

        // Keyboard shortcuts
        document.addEventListener('keydown', (e) => {{
            if (e.key === 'Escape') {{
                if (addCommentPopup.style.display === 'block') {{
                    cancelAddComment();
                }}
            }}
            if (e.key === 'Enter' && e.metaKey) {{
                if (addCommentPopup.style.display === 'block') {{
                    saveComment();
                }} else {{
                    handleSubmit();
                }}
            }}
        }});

        // Click outside to close popup
        document.addEventListener('click', (e) => {{
            if (addCommentPopup.style.display === 'block' &&
                !addCommentPopup.contains(e.target) &&
                !selectionTooltip.contains(e.target)) {{
                cancelAddComment();
            }}
        }});

        // Initialize
        renderComments();
    </script>
</body>
</html>"##,
        title = title,
        escaped_content = escaped_content,
        comments_json = comments_json
    )
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

# Claude-Forma

A Claude Code plugin that enables Claude to display interactive HTML interfaces to gather user input. Perfect for plan reviews with Google Docs-style commenting, custom forms, flight booking interfaces, and more.

## Demo

[![Claude-Forma Demo](https://img.youtube.com/vi/S8dOuNDtHM0/maxresdefault.jpg)](https://youtu.be/S8dOuNDtHM0)

*Click the image above to watch the demo video*

## Features

- **Plan Editor Template**: Display plans with Google Docs-style inline commenting
  - Text selection triggers "Add Comment" tooltip
  - Comments sidebar with resolve/delete actions
  - Editable plan content
  - "Approve Plan" button for quick approval
  - Keyboard shortcuts (Cmd+Enter to submit, Escape to cancel)

- **Custom HTML Template**: Claude has **full control** to generate any UI
  - Complete HTML, CSS, and JavaScript support
  - No sanitization - create rich, interactive experiences
  - Animations, transitions, custom styling
  - Helper functions: `claudeFormaSubmit(data)` and `claudeFormaCancel()`

- **Automatic Window Focus**: Captures the current window before showing UI and restores focus after submission

## Requirements

- macOS (darwin) only
- Rust 1.70+

## Building

```bash
cargo build --release
```

The binary will be at `target/release/claude-forma`.

## Installation as Claude Code Plugin

### Option 1: Local Installation

1. Build the project:
   ```bash
   cargo build --release
   ```

2. Add to your Claude Code MCP configuration (`~/.claude.json` or project `.mcp.json`):
   ```json
   {
     "mcpServers": {
       "claude-forma": {
         "type": "stdio",
         "command": "/path/to/claude-forma/bin/run.sh"
       }
     }
   }
   ```

### Option 2: As a Claude Plugin

The project includes plugin configuration files:
- `.claude-plugin/plugin.json` - Plugin manifest
- `.mcp.json` - MCP server configuration

## MCP Tool: `show_user_interface`

### Input Schema

```json
{
  "template": "plan_editor" | "custom",
  "title": "Window Title",
  "data": {
    "plan_content": "# Plan Content\n\nMarkdown or text...",
    "existing_comments": []
  },
  "custom_html": "<div>Your HTML here</div>",
  "timeout_seconds": 300
}
```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `template` | string | Yes | Either `"plan_editor"` or `"custom"` |
| `title` | string | Yes | Title for the browser window |
| `data` | object | For plan_editor | Contains `plan_content` and optional `existing_comments` |
| `custom_html` | string | For custom | HTML content to display |
| `timeout_seconds` | integer | No | Timeout in seconds (default: 300) |

### Response Schema

```json
{
  "success": true,
  "cancelled": false,
  "timed_out": false,
  "response_data": {
    "approved": true,
    "edited_content": "Modified plan content...",
    "comments": [
      {
        "id": "uuid",
        "selection_start": 0,
        "selection_end": 10,
        "highlighted_text": "selected text",
        "comment_text": "User's comment",
        "author": "User",
        "timestamp": "2024-01-15T10:30:00Z",
        "resolved": false,
        "is_new": true
      }
    ],
    "custom_response": {}
  }
}
```

- `approved`: Set to `true` when user clicks "Approve Plan" (plan_editor only)
- `edited_content`: The potentially modified plan text (plan_editor only)
- `comments`: Array of comments with `is_new` flag for new ones (plan_editor only)
- `custom_response`: JSON data passed to `claudeFormaSubmit()` (custom only)

## Usage Examples

### Plan Editor Template

Ask Claude to review a plan:

> "Create a plan for implementing user authentication and show it to me for review using the plan editor"

Claude will call `show_user_interface` with:
```json
{
  "template": "plan_editor",
  "title": "Review: Authentication Implementation Plan",
  "data": {
    "plan_content": "# Authentication Implementation Plan\n\n## Phase 1: Setup\n..."
  }
}
```

### Custom HTML Template

Ask Claude to create a custom interface:

> "Show me a flight selection interface with 3 flight options"

Claude will call `show_user_interface` with:
```json
{
  "template": "custom",
  "title": "Select Your Flight",
  "custom_html": "<div class='flight-options'>...</div><script>function selectFlight(id) { claudeFormaSubmit({selected: id}); }</script>"
}
```

## Custom HTML API

When using the `custom` template, Claude has **full control** over the HTML. No sanitization is applied - use any HTML, CSS, and JavaScript.

### Helper Functions

```javascript
// Submit data back to Claude (pass any JSON-serializable data)
claudeFormaSubmit({ key: "value", selections: [1, 2, 3] });

// Cancel the interaction
claudeFormaCancel();
```

### Keyboard Shortcuts
- `Escape` - Cancel the interaction

### Example: Rich Interactive UI

```html
<style>
  .card {
    padding: 20px;
    border-radius: 12px;
    cursor: pointer;
    transition: transform 0.2s, box-shadow 0.2s;
  }
  .card:hover {
    transform: translateY(-4px);
    box-shadow: 0 12px 24px rgba(0,0,0,0.15);
  }
  .card.selected { border: 3px solid #667eea; }
</style>

<div class="card" onclick="selectOption(1)">Option 1</div>
<div class="card" onclick="selectOption(2)">Option 2</div>
<button onclick="claudeFormaSubmit({choice: selectedOption})">Confirm</button>

<script>
  let selectedOption = null;
  function selectOption(n) {
    selectedOption = n;
    document.querySelectorAll('.card').forEach((c, i) =>
      c.classList.toggle('selected', i + 1 === n)
    );
  }
</script>
```

## Development

### Testing MCP Server Locally

```bash
# Test initialization
echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' | ./target/release/claude-forma

# Test tools/list
echo '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}' | ./target/release/claude-forma
```

### Project Structure

```
claude-forma/
├── .claude-plugin/
│   └── plugin.json          # Plugin manifest
├── .mcp.json                 # MCP server configuration
├── bin/
│   └── run.sh               # Platform wrapper script
├── src/
│   ├── main.rs              # MCP stdio server entry point
│   ├── mcp/
│   │   ├── mod.rs
│   │   ├── handler.rs       # MCP JSON-RPC handler
│   │   └── tools.rs         # Tool type definitions
│   ├── server.rs            # HTTP server for UI
│   ├── window.rs            # macOS window management
│   ├── platform.rs          # Platform check
│   └── templates/
│       ├── mod.rs
│       ├── plan_editor.rs   # Plan editor HTML
│       └── sanitizer.rs     # Custom HTML wrapper (no sanitization)
├── Cargo.toml
└── README.md
```

## License

MIT

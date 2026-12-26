# Connect ChatGPT to dotlink

## 1. Start dotlink

```bash
cd ~/src/my-project
dotlink
```

Add only the local authority you want:

```bash
dotlink --allow-rw
dotlink --allow-rw --allow-shell
dotlink --allow-rw --allow-shell --allow-network
```

Copy the printed `tunnel_...` ID. Never paste Runtime or Admin API keys into ChatGPT connection fields.

## 2. Register the tunnel in ChatGPT

1. Open **<https://chatgpt.com/plugins>**.
2. Select **Add → Create MCP App**.
3. Name it **abird dotlink** and optionally add a short description.
4. Under **Connection**, choose **Tunnel**.
5. Paste the printed `tunnel_...` ID.
6. Accept the custom-MCP warning and create the MCP app.

If **Create MCP App** is unavailable, enable **Developer mode** under **Settings → Security and login** first.

The tool list is permission-dependent:

```text
read           ls, find, grep, read, bread
write          write, bwrite, mv, rm
read and write cp (read source, write destination)
overlapping rw edit, patch, bedit
shell          + bash (Unix) or pwsh/powershell (Windows), plus jobs_send
any of these   + batch, jobs_list, jobs_get, jobs_read, jobs_ack, jobs_cancel
```

Inspect the exact local surface at any time:

```bash
dotlink --list-tools
dotlink --allow-rw --allow-shell --list-tools
```

## 3. Use it

In a ChatGPT conversation, open the tools menu and enable **abird dotlink**. Ask normally; ChatGPT chooses the MCP tools.

Examples:

```text
Inspect this project and explain its structure.
Run the tests and fix the failures.
Read the local data and build a slide deck from it.
```

After changing tool names, schemas, or permissions, restart dotlink (or press `Ctrl+R` in an interactive run), then open **<https://chatgpt.com/settings/plugins-settings>**, select **abird dotlink**, and click **Refresh tools** before retesting.

## Troubleshooting

If ChatGPT cannot find the tunnel, verify:

- dotlink is running and shows `✓ Connected — ready`;
- the correct `tunnel_...` ID is registered;
- Developer mode is enabled;
- the tunnel belongs to the current ChatGPT workspace;
- the Runtime API key has **Tunnels Read + Use**.

If the tools are listed but never called, the obstacle is ChatGPT-side routing,
not a dotlink failure: whether a conversation invokes a connected MCP tool or
routes the work through its own execution session depends on the model and
workspace policy. No dotlink profile, tunnel, or permission setting forces
either route. Confirm the tools are enabled for that conversation, then ask
explicitly (for example "use the abird dotlink `read` tool on ./file").

# Get Last.fm Session Key

A small Rust tool to generate a **Last.fm session key** using the official web authentication flow.

This script is intended as a **one-time setup helper** for applications or scripts that interact with the Last.fm API and require authenticated user actions (such as loving tracks).

## Description

This tool walks you through the Last.fm authentication process and retrieves a **session key** tied to your Last.fm account.

- Create a temporary authentication request
- Generate a browser authorization URL
- Wait for you to approve the application on Last.fm
- Retrieve and print your personal **session key**

The session key can then be copied and reused in other scripts without repeating the authentication process.

This tool Written in **Rust** to provide a zero-dependency, ultra-fast, and highly portable CLI tool.

- **Zero environment setup**: You do not need to install Python, pip, or configure virtual environments.
- **Static TLS linking**: Built with `rustls` (meaning no OpenSSL dependency). Run it instantly on Linux, macOS, or Windows!
- **Flexible credentials**: Pass your API Key and Secret via command-line arguments, environment variables, or fallback to standard interactive input.

## How It Works

1. **Create an Unauthenticated Network**  
   The script initializes a `LastFMNetwork` using only your API key and API secret (no session key yet).

2. **Generate Authorization URL**  
   A web authentication URL is generated and printed to the terminal. This URL must be opened in your browser so you can authorize the application on Last.fm.

3. **User Authorization**  
   You log into Last.fm (if needed) and approve the app’s access to your account.

4. **Retrieve Session Key**  
   After authorization, the script retrieves your session key and prints it to the console.  
   This key can be reused indefinitely unless revoked.

## Configure the following variables

| Name         | Description             | Suggested Value    |
| ------------ | ----------------------- | ------------------ |
| `API_KEY`    | Your Last.fm API key    | `xxxxxxxxxxxxxxxx` |
| `API_SECRET` | Your Last.fm API secret | `xxxxxxxxxxxxxxxx` |

You can obtain an API key and secret from the  
[Last.fm API authentication page](https://www.last.fm/api/authentication)

# Usage

#### 1. Compile from Source

```bash
cargo build --release
```

The optimized single executable binary will be generated under `target/release/get-lastfm-session-key` (or your global Cargo target directory).

#### 2. Run the Tool

You can run the CLI tool in three elegant ways:

- **Interactive Fallback** (Easiest):

  ```bash
  ./get-lastfm-session-key
  ```

  It will securely prompt you to input your credentials:
  `Enter your Last.fm API Key: ` ...

- **Command Line Arguments**:

  ```bash
  ./get-lastfm-session-key -k <YOUR_API_KEY> -s <YOUR_API_SECRET>
  ```

- **Environment Variables**:
  ```bash
  export LASTFM_API_KEY="xxxxxxxxxxxxxxxx"
  export LASTFM_API_SECRET="xxxxxxxxxxxxxxxx"
  ./get-lastfm-session-key
  ```

---

## Output Example & Instructions

After starting the tool (either Rust or Python):

1. **Open the browser URL** printed by the terminal:
   `https://www.last.fm/api/auth/?api_key=...&token=...`
2. **Authorize the application** on the Last.fm authorization page.
3. Return to the terminal and **press Enter**.
4. The tool will print your permanent SESSION KEY:

   ```
   Success! Authenticated as Last.fm user: USERNAME

   Your Last.fm SESSION KEY is:
     xxxxxxxxxxxxxxxxxxxxxxxxxxxxx

   Keep it secret! You can now paste it into your scripts or apps.
   ```

## Notes & Security

🔐 Keep your session key private — it grants write access to your Last.fm account.

✅ This helper tool only needs to be run once. The obtained session key has an infinite lifetime.

❌ If you revoke access on Last.fm, you will need to generate a new session key.

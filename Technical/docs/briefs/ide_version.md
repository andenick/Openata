# Later: a version for the major IDEs

**Status: noted on 28 December 2026 at the owner's request. Nothing is built, and nothing should be before the owner says so.** When it is built, it goes on a branch of its own first.

The owner's words: a version "that's incorporable into any major IDE", "just put it on a branch for now", then "just note that we're going to build that".

**Two readings. Ask before starting:**

| Reading | What it would be | What exists already |
|---|---|---|
| Code editors (VS Code, JetBrains, Visual Studio, Xcode) | Hear, change and render the tools from the editor, and let its agent use them | The agent program (`ct-agent`) speaks a protocol that many editors can already call, and it renders sound without a music program |
| Music programs (Live, Logic, Cubase, FL Studio, Bitwig, Reaper) | The plugins in each of them | CLAP, VST3 and AU are built already; the installer work covers their folders |

First step for the first reading: a list of which editors call agent programs directly and which need an extension, then one extension that starts the agent program, lists tools and presets, plays a render and shows the window as a picture.

# Security

Fairy is a fork of Hex, so please don't send her problems to Hex. Open an
[issue](https://github.com/harumasa/fairy/issues) that says you found a security problem, without
the details, and you will get a private way to send them. Do not include secrets, private
transcripts, browsing history, or unredacted logs in a public issue.

Custom command handlers and npm dependencies execute locally with the user's
normal permissions. They are supervised for lifecycle and bounded IPC, but they
are not sandboxed.

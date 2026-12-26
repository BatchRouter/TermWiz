# Reporting a vulnerability

Please use GitHub's private vulnerability reporting if available, or contact hello@batchrouter.com privately. Include the OS and version. Remove credentials, tokens and sensitive output from examples.

## Trust boundaries

- A shell is a program with your own permissions. Only start programs and profiles you trust. Keep your PATH, shell startup files, local fonts and TermWiz configuration under your control. Avoid running as administrator or root.
- A profile launches a program with its own argument list. A shell, interpreter or remote client may interpret those arguments as code. Profile variables and snippets are plain text. Never store secrets there.
- TermWiz does not upload data or write transcripts automatically. Shell history, child processes, OS clipboard history and user-initiated exports can retain sensitive content.
- Terminal OSC 52 clipboard access is disabled. Clicking an OSC 8 link with Ctrl copies its target. It never launches a browser. Allowing shell-provided tab titles or auto-copying selections can make it easier for untrusted output to mislead you.
- Pasted control bytes other than line breaks and tabs are removed. A confirmation defaults on for risky pastes. Even one line can run code. Check pasted and dropped text before submitting it. Shell-specific quoting varies.
- Input lock blocks user input to that pane. It does not isolate a process, block protocol replies or suspend execution.
- Saved workspaces start new programs. Closing a tab may stop programs and lose unsaved work. Detached and remote processes can survive closing the window.

Windows and Linux downloads are unsigned. Mac apps use an ad hoc signature and are not notarized. Compare the SHA-256 digest to the release manifest. A checksum alone cannot authenticate a compromised release.

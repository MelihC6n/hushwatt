# Security

Please report security problems privately: open the [Security tab](https://github.com/MelihC6n/hushwatt/security) and choose **Report a vulnerability**. Don't describe the problem in a public issue.

Include the HushWatt version, the Windows version and the steps. This is a spare-time project, so an answer can take a few days.

Fixes go into the newest release only.

HushWatt runs without administrator rights and makes no network connections. Releases are built by GitHub Actions from the tagged source. From 0.2.0 on, each setup file has a signed record of the commit and workflow that built it. Check a download with the [GitHub CLI](https://cli.github.com):

```
gh attestation verify HushWatt-Setup.exe --repo MelihC6n/hushwatt
```

The setup file itself isn't code-signed yet.

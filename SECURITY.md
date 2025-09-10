# Security Policy

## Supported Versions

We actively maintain and provide security updates for the following versions:

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |

## Reporting a Vulnerability

We take the security of Tipzy seriously. If you believe you have found a security vulnerability, please report it to us as described below.

### Please DO NOT report security vulnerabilities through public GitHub issues.

Instead, please report them via email to: **oluwadarasimiadedigba1@gmail.com** (or your actual security email)

You should receive a response within 48 hours. If for some reason you do not, please follow up via email to ensure we received your original message.

Please include the following information in your report:

- Type of issue (buffer overflow, SQL injection, cross-site scripting, etc.)
- Full paths of source file(s) related to the manifestation of the issue
- The location of the affected source code (tag/branch/commit or direct URL)
- Any special configuration required to reproduce the issue
- Step-by-step instructions to reproduce the issue
- Proof-of-concept or exploit code (if possible)
- Impact of the issue, including how an attacker might exploit the issue

This information will help us triage your report more quickly.

## Preferred Languages

We prefer all communications to be in English.

## Security Best Practices

### For Users
- Never share your private keys
- Always verify transaction details before signing
- Use secure networks when interacting with the platform
- Keep your wallet software updated
- Only claim tips from trusted sources

### For Developers
- Never commit private keys to version control
- Use environment variables for sensitive configuration
- Test thoroughly on devnet before mainnet deployment
- Follow secure coding practices
- Regularly update dependencies

### Smart Contract Security
- All mathematical operations include overflow protection
- Input validation on all user-provided data
- PDA derivation prevents unauthorized access
- Fee calculations use safe arithmetic
- Event emissions for audit trails

## Known Security Considerations

### Trust Model
- Users must trust the smart contract implementation
- Paymaster accounts require operational security
- Social platform integrations inherit platform risks
- Private key management is user responsibility

### Operational Security
- Paymaster private keys must be securely stored
- Fee vault access requires secure key management
- RPC endpoints should use secure connections
- Bot tokens require secure storage and rotation

## Security Updates

Security updates will be released as follows:
- Critical: Within 24-48 hours
- High: Within 1 week
- Medium: Within 1 month
- Low: Next regular release

Updates will be announced via:
- GitHub security advisories
- Project Discord/Telegram
- README updates
- Release notes

## Audit Status

- Internal security review: Complete
- External audit: Planned
- Bug bounty program: Under consideration

## Responsible Disclosure

We kindly ask that you:
- Give us reasonable time to investigate and mitigate an issue before public exposure
- Make a good faith effort to avoid privacy violations and data destruction
- Contact us before engaging in any security testing
- Do not access or modify data that is not your own

## Recognition

We believe in recognizing security researchers who help make Tipzy safer. Depending on the severity and impact of the vulnerability, we may:
- Publicly acknowledge your responsible disclosure
- Add you to our Hall of Fame (if we create one)
- Provide token rewards (future consideration)
- Issue you a certificate of appreciation

Thank you for helping keep Tipzy and our users safe!
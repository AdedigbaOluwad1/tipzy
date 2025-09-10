# Contributing to Tipzy

We welcome contributions to Tipzy! This document provides guidelines for contributing to the project.

## Getting Started

1. Fork the repository
2. Clone your fork locally
3. Install dependencies: `npm install`
4. Set up your development environment following the README
5. Create a feature branch: `git checkout -b feature/your-feature-name`

## Development Setup

### Prerequisites
- Rust (latest stable)
- Solana CLI v2.2.19+
- Anchor Framework v0.31.1+
- Node.js v22.17.0+

### Environment Variables
Copy `.env.example` to `.env` and fill in your private keys:
```
WALLET_PRIVATE_KEY="your_base58_private_key"
RECIPIENT_PRIVATE_KEY="test_recipient_private_key"
```

### Building and Testing
```bash
# Build the program
anchor build

# Run tests
anchor test

# Run specific test
anchor test -- --grep "specific test name"
```

## Contribution Areas

### Smart Contract Development
- Bug fixes and optimizations
- New instruction implementations
- Gas optimization improvements
- Security enhancements

### Bot Integrations
- Telegram bot improvements
- Discord bot development
- Twitter/X integration
- New social platform support

### Frontend/Backend
- Web dashboard development
- Mobile app contributions
- API development
- Analytics tools

### Documentation
- Code documentation
- Tutorial creation
- API documentation
- Translation efforts

## Code Style

### Rust Code
- Follow standard Rust formatting (`cargo fmt`)
- Use meaningful variable names
- Add comprehensive comments for complex logic
- Handle errors explicitly

### TypeScript/JavaScript
- Use ESLint and Prettier for formatting
- Follow async/await patterns
- Add JSDoc comments for functions
- Use TypeScript types consistently

## Testing Requirements

- All new features must include tests
- Tests should cover both success and error cases
- Integration tests for bot functionality
- Smart contract tests for all instructions

## Pull Request Process

1. **Create Descriptive PRs**: Use clear titles and descriptions
2. **Reference Issues**: Link to related issues if applicable
3. **Add Tests**: Ensure your changes are tested
4. **Update Documentation**: Update relevant docs
5. **Follow Code Style**: Use project formatting standards

### PR Template
```markdown
## Description
Brief description of changes

## Type of Change
- [ ] Bug fix
- [ ] New feature
- [ ] Breaking change
- [ ] Documentation update

## Testing
- [ ] Tests pass locally
- [ ] New tests added for features
- [ ] Manual testing completed

## Checklist
- [ ] Code follows style guidelines
- [ ] Self-review completed
- [ ] Documentation updated
- [ ] No new warnings introduced
```

## Security Considerations

- Never commit private keys or sensitive data
- Review smart contract changes carefully
- Test thoroughly on devnet before mainnet
- Report security issues privately via email

## Community Guidelines

- Be respectful and inclusive
- Help newcomers to blockchain development
- Focus on constructive feedback
- Collaborate openly and transparently

## Reporting Issues

When reporting bugs, please include:
- Steps to reproduce
- Expected vs actual behavior
- Environment details (OS, versions, etc.)
- Error messages or logs
- Screenshots if applicable

## Recognition

Contributors will be recognized in:
- README acknowledgments
- Release notes
- Community shoutouts
- Potential token rewards (future)

## Questions?

- Join our Discord community
- Open a discussion on GitHub
- Reach out via Twitter/X

Thank you for contributing to Tipzy!
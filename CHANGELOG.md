# Changelog

All notable changes to Tipzy will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial project setup and documentation

### Changed
- N/A

### Deprecated
- N/A

### Removed
- N/A

### Fixed
- N/A

### Security
- N/A

## [1.0.0] - 2025-09-10

### Added
- Core smart contract implementation
- SOL tipping functionality with PDA vaults
- SPL token tipping support
- Paymaster system for gasless claiming
- Comprehensive test suite
- Basic project documentation
- Fee collection mechanism (1% platform fee)
- Event emission for all operations
- Error handling and input validation

### Smart Contract Features
- `transfer_sol` - Direct SOL transfers
- `tip_user_sol` - Create SOL tips in vaults
- `claim_sol_tip` - Claim SOL from vaults
- `tip_user_token` - Create token tips in vault ATAs
- `claim_token_tip` - Claim tokens from vault ATAs

### Security
- PDA-based vault system for secure tip storage
- Overflow protection in fee calculations
- Input validation for all operations
- Access control through PDA derivation

---

## Template for Future Releases

## [Version] - YYYY-MM-DD

### Added
- New features

### Changed  
- Changes to existing functionality

### Deprecated
- Soon-to-be removed features

### Removed
- Removed features

### Fixed
- Bug fixes

### Security
- Security improvements
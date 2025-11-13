# Decentralized Payroll System

## Project Description

The Decentralized Payroll System is a blockchain-based automated payroll management solution built on the Stellar network using Soroban smart contracts. This system enables businesses to manage employee payments efficiently using XLM or stablecoins, ensuring transparency, automation, and security in salary disbursements. The smart contract handles employee registration, salary processing, employee management, and comprehensive payroll statistics tracking.

## Project Vision

Our vision is to revolutionize traditional payroll systems by leveraging blockchain technology to create a transparent, efficient, and decentralized payment infrastructure. We aim to:

- **Eliminate intermediaries** in payroll processing, reducing costs and delays
- **Ensure transparency** with immutable blockchain records of all transactions
- **Enable global payments** with cryptocurrency, removing geographical barriers
- **Automate payroll processes** to reduce human error and administrative overhead
- **Provide real-time tracking** of payments and employee status
- **Empower businesses** of all sizes with enterprise-grade payroll solutions accessible through smart contracts

By building on the Stellar network with Soroban, we combine the speed and low transaction costs of Stellar with the programmability of smart contracts, creating an ideal platform for payroll management.

## Key Features

### 1. **Employee Management**
   - Add new employees to the payroll system with their wallet address and salary
   - Each employee receives a unique ID for tracking and management
   - Store comprehensive employee information including salary, payment history, and active status

### 2. **Automated Payment Processing**
   - Process salary payments to employees with a single function call
   - Automatic timestamp recording for payment tracking
   - Update payment history for audit and compliance purposes

### 3. **Employee Status Control**
   - Deactivate employees when they leave the organization
   - Maintain historical records of all employees (active and inactive)
   - Prevent accidental double payments or unauthorized transactions

### 4. **Comprehensive Statistics Dashboard**
   - Track total number of employees (current and historical)
   - Monitor active employee count in real-time
   - Calculate total disbursed amounts for budgeting and financial reporting

### 5. **Blockchain Security & Transparency**
   - All transactions recorded immutably on the Stellar blockchain
   - Transparent payment history accessible to authorized parties
   - Cryptographic security ensuring data integrity

### 6. **Data Persistence**
   - Extended TTL (Time To Live) for contract storage ensuring long-term data availability
   - Reliable data retrieval with default fallback values

## Future Scope

### Short-term Enhancements (3-6 months)
- **Multi-currency Support**: Enable payments in multiple stablecoins (USDC, EURC, etc.)
- **Scheduled Payments**: Implement automatic recurring payments on specified dates
- **Payment History**: Detailed transaction logs for each employee
- **Salary Adjustments**: Functions to update employee salaries with approval workflows

### Medium-term Features (6-12 months)
- **Role-Based Access Control**: Implement admin, manager, and employee permission levels
- **Tax Calculations**: Automatic tax deduction and reporting features
- **Bonus & Incentive Management**: Support for performance bonuses and one-time payments
- **Department Management**: Organize employees by departments with separate budgets
- **Payment Approval Workflow**: Multi-signature approval for large payments

### Long-term Goals (1-2 years)
- **Integration with HR Systems**: Connect with popular HR management platforms
- **Decentralized Identity**: Integration with DID (Decentralized Identity) for employee verification
- **Cross-chain Compatibility**: Expand to other blockchain networks for maximum flexibility
- **AI-powered Analytics**: Predictive analytics for payroll forecasting and optimization
- **Mobile Application**: Dedicated mobile app for employees to track payments and managers to approve transactions
- **Compliance Automation**: Built-in compliance with labor laws across different jurisdictions
- **Smart Contract Upgradability**: Implement proxy patterns for seamless contract upgrades

### Advanced Features
- **Payroll Loans**: Employee advance payment system with automatic deductions
- **Benefits Management**: Track and manage employee benefits (health insurance, retirement plans)
- **Time-tracking Integration**: Connect with time-tracking systems for hourly wage calculations
- **Invoice Generation**: Automatic invoice and payment receipt generation
- **Multi-signature Treasury**: Enhanced security for company funds with multi-sig wallets

---

## Technical Specifications

**Blockchain**: Stellar Network  
**Smart Contract Platform**: Soroban  
**Language**: Rust  
**Storage TTL**: 5000 ledgers (~7 hours)

## Contract Functions

1. `add_employee(emp_address: Address, salary: i128) -> u64` - Register new employee
2. `process_payment(emp_id: u64)` - Execute salary payment
3. `deactivate_employee(emp_id: u64)` - Deactivate employee from payroll
4. `view_employee(emp_id: u64) -> Employee` - Retrieve employee details
5. `view_payroll_stats() -> PayrollStats` - Get overall payroll statistics

## Getting Started

### Prerequisites
- Rust toolchain
- Soroban CLI
- Stellar account with XLM for deployment

### Deployment
```bash
# Build the contract
soroban contract build

# Deploy to testnet
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/payroll_contract.wasm \
  --source <YOUR_SECRET_KEY> \
  --network testnet
```

### Usage Example
```bash
# Add an employee
soroban contract invoke \
  --id <CONTRACT_ID> \
  --source <ADMIN_SECRET_KEY> \
  --network testnet \
  -- add_employee \
  --emp_address <EMPLOYEE_ADDRESS> \
  --salary 500000000

# Process payment
soroban contract invoke \
  --id <CONTRACT_ID> \
  --source <ADMIN_SECRET_KEY> \
  --network testnet \
  -- process_payment \
  --emp_id 1
```

---

**License**: MIT  
**Version**: 1.0.0  
**Last Updated**: November 2025

For questions, contributions, or support, please open an issue in the repository.

## Contract Details
CD5MHDCIHIRQFJI5LAEBXGLT6TOQAG2RKU5W7YYUGAC77RRXSHLEIUFK
![alt text](image.png)
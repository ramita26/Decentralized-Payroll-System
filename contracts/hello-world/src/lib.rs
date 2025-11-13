#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, Address, symbol_short};

// Structure to store employee payroll information
#[contracttype]
#[derive(Clone)]
pub struct Employee {
    pub emp_address: Address,
    pub salary: i128,
    pub last_paid: u64,
    pub is_active: bool,
}

// Mapping employee ID to Employee struct
#[contracttype]
pub enum EmployeeBook {
    Employee(u64)
}

// Counter for employee IDs
const EMP_COUNT: Symbol = symbol_short!("EMP_CNT");

// Structure to track overall payroll statistics
#[contracttype]
#[derive(Clone)]
pub struct PayrollStats {
    pub total_employees: u64,
    pub active_employees: u64,
    pub total_disbursed: i128,
}

const PAYROLL_STATS: Symbol = symbol_short!("PAY_STAT");

#[contract]
pub struct PayrollContract;

#[contractimpl]
impl PayrollContract {
    
    // Function to add a new employee to the payroll system
    pub fn add_employee(env: Env, emp_address: Address, salary: i128) -> u64 {
        // Get current employee count
        let mut emp_count: u64 = env.storage().instance().get(&EMP_COUNT).unwrap_or(0);
        emp_count += 1;
        
        let current_time = env.ledger().timestamp();
        
        // Create new employee record
        let new_employee = Employee {
            emp_address: emp_address.clone(),
            salary,
            last_paid: current_time,
            is_active: true,
        };
        
        // Store employee data
        env.storage().instance().set(&EmployeeBook::Employee(emp_count), &new_employee);
        env.storage().instance().set(&EMP_COUNT, &emp_count);
        
        // Update payroll statistics
        let mut stats = Self::view_payroll_stats(env.clone());
        stats.total_employees += 1;
        stats.active_employees += 1;
        env.storage().instance().set(&PAYROLL_STATS, &stats);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Employee added with ID: {}", emp_count);
        emp_count
    }
    
    // Function to process salary payment for an employee
    pub fn process_payment(env: Env, emp_id: u64) {
        let mut employee = Self::view_employee(env.clone(), emp_id);
        
        // Verify employee exists and is active
        if !employee.is_active || employee.salary == 0 {
            log!(&env, "Employee not found or inactive");
            panic!("Employee not found or inactive");
        }
        
        let current_time = env.ledger().timestamp();
        
        // Update last paid timestamp
        employee.last_paid = current_time;
        
        // Store updated employee data
        env.storage().instance().set(&EmployeeBook::Employee(emp_id), &employee);
        
        // Update total disbursed amount
        let mut stats = Self::view_payroll_stats(env.clone());
        stats.total_disbursed += employee.salary;
        env.storage().instance().set(&PAYROLL_STATS, &stats);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Payment of {} processed for Employee ID: {}", employee.salary, emp_id);
    }
    
    // Function to deactivate an employee from payroll
    pub fn deactivate_employee(env: Env, emp_id: u64) {
        let mut employee = Self::view_employee(env.clone(), emp_id);
        
        if !employee.is_active {
            log!(&env, "Employee already inactive");
            panic!("Employee already inactive");
        }
        
        employee.is_active = false;
        
        // Store updated employee data
        env.storage().instance().set(&EmployeeBook::Employee(emp_id), &employee);
        
        // Update statistics
        let mut stats = Self::view_payroll_stats(env.clone());
        stats.active_employees -= 1;
        env.storage().instance().set(&PAYROLL_STATS, &stats);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Employee ID: {} deactivated", emp_id);
    }
    
    // Function to view employee details by ID
    pub fn view_employee(env: Env, emp_id: u64) -> Employee {
        let key = EmployeeBook::Employee(emp_id);
        
        env.storage().instance().get(&key).unwrap_or(Employee {
            emp_address: Address::from_string(&soroban_sdk::String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            salary: 0,
            last_paid: 0,
            is_active: false,
        })
    }
    
    // Function to view overall payroll statistics
    pub fn view_payroll_stats(env: Env) -> PayrollStats {
        env.storage().instance().get(&PAYROLL_STATS).unwrap_or(PayrollStats {
            total_employees: 0,
            active_employees: 0,
            total_disbursed: 0,
        })
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::Env;
    
    #[test]
    fn test_add_employee() {
        let env = Env::default();
        let contract_id = env.register_contract(None, PayrollContract);
        let client = PayrollContractClient::new(&env, &contract_id);
        
        let emp_address = Address::from_string(&soroban_sdk::String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF"));
        let emp_id = client.add_employee(&emp_address, &5000);
        
        assert_eq!(emp_id, 1);
    }
}
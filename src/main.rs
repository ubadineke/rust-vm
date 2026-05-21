use std::collections::HashMap;
use Operand::*;

fn main() {

    let program = vec![
        // Instruction::Move(0, Immediate(8)),
        Instruction::Move(1, Immediate(2)),
        Instruction::Store(1, 100),
        Instruction::Load(4, 100),
        Instruction::Move(0, Register(4))
        // Instruction::Exit,
        // Instruction::Add(0, Register(1)),
        // Instruction::Div(0, Register(1)),
        // Instruction::Move(1, Immediate(5)),
        // Instruction::Jeq(Register(0), Register(1), 9),
        // Instruction::Mul(0, Immediate(4)),
        // Instruction::Add(0, Immediate(4)),
        
    ];
    let mut vm = VM::new(program);
    let result = vm.run(true);
    println!("Result is {}", result.unwrap());
}

//INSTRUCTION
//The first field represents the destination register
#[derive(Clone, Debug)]
pub enum Instruction {
    Add(usize, Operand),
    Sub(usize, Operand),
    Mul(usize, Operand),
    Div(usize, Operand),
    Jmp(usize),
    Jeq(Operand, Operand, usize),
    Jge(Operand, Operand, usize),
    Jlt(Operand, Operand, usize),
    Load(usize, usize), //here the usize represents the memory address
    Store(usize, usize),
    Move(usize, Operand),
    Exit,
}


//OPERAND
#[derive(Clone, Debug)]
pub enum Operand {
    Register(i16),
    Immediate(i16), 
    // Label() -- future for jumps
}

//VM
#[derive(Debug)]
pub struct VM {
    registers: [i16; 11],
    pc: usize,
    memory: HashMap<usize, i16>,
    program: Vec<Instruction>,
}

impl VM {
    fn new(program: Vec<Instruction>) -> Self {
        VM {
            registers: [0; 11],
            pc: 0,
            memory: HashMap::new(),
            program,
        }
    }

    fn read_operand(&self, op: &Operand) -> Result<i16, VMError> {
        match op {
            Operand::Register(r) => {
                if *r as usize >= self.registers.len() {
                    return Err(VMError::InvalidRegister);
                }
                Ok(self.registers[*r as usize])
            }
            Operand::Immediate(v) => Ok(*v),
        }
    }

    fn execute_ix(&mut self, instruction: &Instruction) -> Result<(), VMError> {
        match instruction {
            Instruction::Add(dest, src) => {
                if dest >= &self.registers.len() {
                    return Err(VMError::InvalidRegister);
                }
                self.registers[*dest] += self.read_operand(&src)?;
                self.pc += 1;
                Ok(())
            }

            Instruction::Sub(dest, src) => {
                if dest >= &self.registers.len() {
                    return Err(VMError::InvalidRegister);
                }
                self.registers[*dest] -= self.read_operand(&src)?;
                self.pc += 1;
                Ok(())
            }

            Instruction::Mul(dest, src) => {
                if dest >= &self.registers.len() {
                    return Err(VMError::InvalidRegister);
                }
                self.registers[*dest] *= self.read_operand(&src)?;
                self.pc += 1;
                Ok(())
            }

            Instruction::Div(dest, src) => {
                if dest >= &self.registers.len() {
                    return Err(VMError::InvalidRegister);
                }
                if self.read_operand(&src)? == 0 {
                    return Err(VMError::DivisionByZero);
                }

                self.registers[*dest] /= self.read_operand(&src)?;
                self.pc += 1;
                Ok(())
            }

            Instruction::Move(dest, src) => {
                if dest >= &self.registers.len() {
                    return Err(VMError::InvalidRegister);
                }
                self.registers[*dest] = self.read_operand(&src)?;
                self.pc += 1;
                Ok(())
            }

            Instruction::Jmp(dest) => {
                if dest >= &self.program.len() {
                    return Err(VMError::InvalidProgramCounter);
                }
                self.pc = *dest;
                Ok(())
            }

            Instruction::Jeq(src1, src2, target) => {
                let a = self.read_operand(src1)?;
                let b = self.read_operand(src2)?;

                if a == b {
                    self.pc = *target;
                }

                Ok(())
            }

            Instruction::Jge(src1, src2, target) => {
                let a = self.read_operand(src1)?;
                let b = self.read_operand(src2)?;

                if a >= b {
                    self.pc = *target;
                }

                Ok(())
            }

            Instruction::Jlt(src1, src2, target) => {
                let a = self.read_operand(src1)?;
                let b = self.read_operand(src2)?;

                if a < b {
                    self.pc = *target;
                }

                Ok(())
            }

            Instruction::Load(dest, addr) => {
                if dest >= &self.registers.len() {
                    return Err(VMError::InvalidRegister);
                }

                let value = self.memory.get(addr).unwrap_or(&0);
                self.registers[*dest] = *value;
                self.pc += 1;
                Ok(())
            }

            Instruction::Store(dest, addr) => {
                if dest >= &self.registers.len() {
                    return Err(VMError::InvalidRegister);
                }

                let value = self.registers[*dest];
                self.memory.insert(*addr, value);
                self.pc += 1;
                Ok(())
            }

            Instruction::Exit => {
                self.pc = self.program.len();
                Ok(())
            }
        }
    }

    fn run(&mut self, debug: bool) -> Result<i16, VMError> {
        while self.pc < self.program.len() {
            let instruction = &self.program[self.pc].clone();

            if debug {
                println!("PC={}: {:?}", self.pc, instruction);
                println!("Registers: {:?}", self.registers);
                println!("Memory: {:?}", self.memory);
                println!();
            }
            self.execute_ix(instruction)?;
        }
        Ok(self.registers[0])
    }
}

#[derive(Debug)]
pub enum VMError {
    InvalidRegister,
    DivisionByZero,
    InvalidProgramCounter,
}
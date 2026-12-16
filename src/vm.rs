use std::collections::HashMap;

use crate::compiler::{CompiledProgram, OpCode};

#[derive(Debug, Clone, PartialEq)]
enum Value {
    Int(i64),
    Str(String),
    Null,
}

impl Value {
    fn as_int(&self) -> Result<i64, String> {
        match self {
            Value::Int(n) => Ok(*n),
            other => Err(format!("Expected integer value, found {:?}", other)),
        }
    }

    fn is_truthy(&self) -> bool {
        match self {
            Value::Int(n) => *n != 0,
            Value::Str(s) => !s.is_empty(),
            Value::Null => false,
        }
    }

    fn is_null(&self) -> bool {
        matches!(self, Value::Null)
    }

    fn equals(&self, other: &Value) -> i64 {
        let eq = match (self, other) {
            (Value::Int(a), Value::Int(b)) => a == b,
            (Value::Str(a), Value::Str(b)) => a == b,
            (Value::Null, Value::Null) => true,
            _ => false,
        };
        if eq { 1 } else { 0 }
    }
}

struct CallFrame {
    return_ip: usize,
    code: Vec<OpCode>,
    locals: HashMap<String, Value>,
}

pub struct VM {
    stack: Vec<Value>,
    globals: HashMap<String, Value>,
    frames: Vec<CallFrame>,
    pub outputs: Vec<i64>,
}

impl VM {
    pub fn new() -> Self {
        Self {
            stack: Vec::new(),
            globals: HashMap::new(),
            frames: Vec::new(),
            outputs: Vec::new(),
        }
    }

    fn pop(&mut self) -> Result<Value, String> {
        self.stack
            .pop()
            .ok_or_else(|| "VM stack underflow".to_string())
    }

    pub fn run(&mut self, program: &CompiledProgram) -> Result<(), String> {
        let mut ip: usize = 0;
        let mut current_code = program.main_code.clone();
        let mut current_locals: HashMap<String, Value> = HashMap::new();

        while ip < current_code.len() {
            match &current_code[ip] {
                OpCode::PushConst(n) => {
                    self.stack.push(Value::Int(*n));
                    ip += 1;
                }
                OpCode::PushStr(s) => {
                    self.stack.push(Value::Str(s.clone()));
                    ip += 1;
                }
                OpCode::PushNull => {
                    self.stack.push(Value::Null);
                    ip += 1;
                }
                OpCode::Pop => {
                    let _ = self.pop()?;
                    ip += 1;
                }
                OpCode::Dup => {
                    let top = self
                        .stack
                        .last()
                        .cloned()
                        .ok_or_else(|| "VM stack underflow on Dup".to_string())?;
                    self.stack.push(top);
                    ip += 1;
                }
                OpCode::LoadVar(name) => {
                    let val = if let Some(v) = current_locals.get(name) {
                        v.clone()
                    } else if let Some(v) = self.globals.get(name) {
                        v.clone()
                    } else {
                        return Err(format!("Undefined variable: '{}'", name));
                    };
                    self.stack.push(val);
                    ip += 1;
                }
                OpCode::StoreVar(name) => {
                    let val = self.pop()?;
                    if self.frames.is_empty() {
                        self.globals.insert(name.clone(), val);
                    } else {
                        current_locals.insert(name.clone(), val);
                    }
                    ip += 1;
                }
                OpCode::Add => {
                    let b = self.pop()?.as_int()?;
                    let a = self.pop()?.as_int()?;
                    self.stack.push(Value::Int(a + b));
                    ip += 1;
                }
                OpCode::Sub => {
                    let b = self.pop()?.as_int()?;
                    let a = self.pop()?.as_int()?;
                    self.stack.push(Value::Int(a - b));
                    ip += 1;
                }
                OpCode::Mul => {
                    let b = self.pop()?.as_int()?;
                    let a = self.pop()?.as_int()?;
                    self.stack.push(Value::Int(a * b));
                    ip += 1;
                }
                OpCode::Div => {
                    let b = self.pop()?.as_int()?;
                    let a = self.pop()?.as_int()?;
                    if b == 0 {
                        return Err("Division by zero in VM".to_string());
                    }
                    self.stack.push(Value::Int(a / b));
                    ip += 1;
                }
                OpCode::Eq => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    self.stack.push(Value::Int(a.equals(&b)));
                    ip += 1;
                }
                OpCode::Ne => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    let res = if a.equals(&b) == 0 { 1 } else { 0 };
                    self.stack.push(Value::Int(res));
                    ip += 1;
                }
                OpCode::Lt => {
                    let b = self.pop()?.as_int()?;
                    let a = self.pop()?.as_int()?;
                    self.stack.push(Value::Int(if a < b { 1 } else { 0 }));
                    ip += 1;
                }
                OpCode::Gt => {
                    let b = self.pop()?.as_int()?;
                    let a = self.pop()?.as_int()?;
                    self.stack.push(Value::Int(if a > b { 1 } else { 0 }));
                    ip += 1;
                }
                OpCode::JumpIfFalse(target) => {
                    let cond = self.pop()?;
                    if !cond.is_truthy() {
                        ip = *target;
                    } else {
                        ip += 1;
                    }
                }
                OpCode::JumpIfTrue(target) => {
                    let cond = self.pop()?;
                    if cond.is_truthy() {
                        ip = *target;
                    } else {
                        ip += 1;
                    }
                }
                OpCode::JumpIfNotNull(target) => {
                    let top = self
                        .stack
                        .last()
                        .ok_or_else(|| "VM stack underflow on JumpIfNotNull".to_string())?;
                    if !top.is_null() {
                        ip = *target;
                    } else {
                        ip += 1;
                    }
                }
                OpCode::Jump(target) => {
                    ip = *target;
                }
                OpCode::Call { name, arg_count } => {
                    let fn_chunk = program
                        .functions
                        .get(name)
                        .cloned()
                        .ok_or_else(|| format!("Undefined function: '{}'", name))?;

                    if *arg_count != fn_chunk.params.len() {
                        return Err(format!(
                            "Function '{}' expected {} arguments, got {}",
                            name,
                            fn_chunk.params.len(),
                            arg_count
                        ));
                    }

                    let mut arg_vals = Vec::with_capacity(*arg_count);
                    for _ in 0..*arg_count {
                        arg_vals.push(self.pop()?);
                    }
                    arg_vals.reverse();

                    let mut new_locals = HashMap::new();
                    for (param, val) in fn_chunk.params.iter().zip(arg_vals.into_iter()) {
                        new_locals.insert(param.clone(), val);
                    }

                    self.frames.push(CallFrame {
                        return_ip: ip + 1,
                        code: std::mem::replace(&mut current_code, fn_chunk.code),
                        locals: std::mem::replace(&mut current_locals, new_locals),
                    });
                    ip = 0;
                }
                OpCode::Return => {
                    let frame = self
                        .frames
                        .pop()
                        .ok_or_else(|| "Unexpected return outside function frame".to_string())?;
                    ip = frame.return_ip;
                    current_code = frame.code;
                    current_locals = frame.locals;
                }
                OpCode::Show => {
                    let val = self.pop()?;
                    match &val {
                        Value::Int(n) => {
                            self.outputs.push(*n);
                            println!("{}", n);
                        }
                        Value::Str(s) => {
                            println!("{}", s);
                        }
                        Value::Null => {
                            println!("null");
                        }
                    }
                    ip += 1;
                }
                OpCode::Halt => {
                    break;
                }
            }
        }

        Ok(())
    }
}
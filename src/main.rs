struct Todo {
    description: String,
    completed: bool,
}

impl Todo {
    fn new(description: String) -> Todo {
        Todo {
            description,
            completed: false,
        }
    }

    fn mark_completed(&mut self) {
        return self.completed = true;
    }
}

struct TodoList {
    todos: Vec<Todo>,
}

impl TodoList {
    fn new() -> TodoList {
        TodoList { todos: Vec::new() }
    }

    fn add(&mut self, description: String) {
        let todo = Todo::new(description);
        self.todos.push(todo);
    }

    fn remove(&mut self, index: usize) {
        if index < self.todos.len() {
            self.todos.remove(index);
        }
    }

    fn complete(&mut self, index: usize) {
        if index < self.todos.len() {
            self.todos[index].mark_completed();
        }
    }

    fn list(&self) {
        for (i, todo) in self.todos.iter().enumerate() {
            let status = if todo.completed { "✔️" } else { "❌" };
            println!("{}: {}, {}", i + 1, todo.description, status)
        }
    }
}

use std::io::{self, Write};
fn main() {
    let mut todo_list = TodoList::new();

    loop {
        println!("\n1. Add Todo");
        println!("2. Remove Todo");
        println!("3. Complete Todo");
        println!("4. List Todo");
        println!("5. Exit");

        print!("Masukan opsi angka yang anda inginkan: ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let pilihan: u32 = input.trim().parse().unwrap_or(0);

        match pilihan {
            1 => {
                println!("Masukan todo anda: ");
                io::stdout().flush().unwrap();
                let mut description = String::new();
                io::stdin().read_line(&mut description).unwrap();
                todo_list.add(description);
            }
            2 => {
                todo_list.list();
                println!("Masukan todo anda yang akan di hapus: ");
                io::stdout().flush().unwrap();
                let mut index = String::new();
                io::stdin().read_line(&mut index).unwrap();
                let index: usize = index.trim().parse().unwrap_or(0) - 1;
                todo_list.remove(index);
            }
            3 => {
                todo_list.list();
                println!("Masukan todo anda yang akan di tandai: ");
                io::stdout().flush().unwrap();
                let mut index = String::new();
                io::stdin().read_line(&mut index).unwrap();
                let index: usize = index.trim().parse().unwrap_or(0) - 1;
                todo_list.complete(index);
            }
            4 => {
                todo_list.list();
            }
            5 => {
                println!("GoodBye");
                break;
            }
            _ => println!("Opsi yang anda masukan salah"),
        }
    }
}

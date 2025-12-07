use std::io::stdin;

fn menu() {
    println!("Menu: ");
    println!("1. Add a task");
    println!("2. View tasks");
    println!("3. Update a task");
    println!("4. Delete a task");
    println!("5. Exit");
}

fn main() {
    menu();
    let mut tasks: Vec <String> = Vec::new();
    
    loop {
        let mut choice: String = String::new();

        if stdin().read_line(&mut choice).is_ok() {
            println!("{}", choice);

            match choice.trim() {
                "1" => {
                    println!("Add a task");
                    let mut task: String = String::new();
                    if stdin().read_line(&mut task).is_ok() {
                        tasks.push(task.trim().to_string());
                        println!("Task Successfully added: {}", task.trim());
                    }
                }
                "2" => {
                    println!("View tasks");
                    for (index, task) in tasks.iter().enumerate() {
                        println!("{}. {}", index + 1, task);
                    }
                }
                "3" => {
                    println!("Update a task");
                    let mut id: String = String::new();
                    if stdin().read_line(&mut id).is_ok() {
                        if let Ok(id_32) = id.trim().parse::<u32>() {
                            if id_32 > 0 && id_32 < tasks.len() as u32 {
                                println!("Enter new task: ");
                                let mut new_task: String = String::new();
                                if stdin().read_line(&mut new_task).is_ok() {
                                    tasks[id_32 as usize - 1] = new_task.trim().to_string();
                                    println!("Task Successfully updated: {}", new_task.trim());
                                }
                            } else {
                                println!("Task not found: {}", id_32);
                            }
                        }
                    }
                }
                "4" => {
                    println!("Delete a task");
                    let mut id: String = String::new();
                    if stdin().read_line(&mut id).is_ok() {
                        if let Ok(id_32) = id.trim().parse::<u32>() {
                            if id_32 as usize > 0 && id_32 as usize >= tasks.len() {
                                tasks.remove(id_32 as usize -1);
                                println!("Task Successfully deleted: {}", id_32);
                            } else {
                                println!("Task not found: {}", id_32);
                            }
                        };
                    }
                }
                "5" => {
                    println!("Exit");
                    break;
                }
                _ => {
                    println!("Invalid choice");
                }
            }
        };
    }
}

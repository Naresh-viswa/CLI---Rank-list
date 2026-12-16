use std::io;

fn main(){
    let mut list:Vec<(String, i32, i32, i32, i32)> = Vec::new();
    loop {
    println!("1. Add student");
    println!("2. Show rank list");
    println!("3. Exit");
    println!("enter your option");

    let mut option = String::new();

    io::stdin()
    .read_line(&mut option);
    if option.trim()=="1"{
        let mut name = String::new();
        let mut maths = String::new();
        let mut science = String::new();
        let mut english = String::new();
        println!("enter student name");
        io::stdin()
        .read_line(&mut name);
        println!("enter maths marks");
        io::stdin()
         .read_line(&mut maths);
        println!("enter science marks");
        io::stdin()
        .read_line(&mut science);
        println!("enter english marks");
        io::stdin()
        .read_line(&mut english);
        
        let m1:i32 = maths.trim().parse().unwrap();
        let m2:i32 = science.trim().parse().unwrap();
        let m3:i32 = english.trim().parse().unwrap();
        let total = m1+m2+m3;
        
        let student = (name.trim().to_string(), m1, m2, m3, total);
        list.push(student);
    } else if option.trim()=="2"{
        println!("Rank list");
        list.sort_by(|a,b| b.4.cmp(&a.4));
        let mut rank = 1;
        for student in &list{
            println!("{}. {} - maths:{} science:{} english:{} total:{}",
            rank,
            student.0,
            student.1,
            student.2,
            student.3,
            student.4);
        }
        rank +=1;
    } else if option.trim()=="3"{
        break;
    } else {
        println!("invalid option");
    }
}
}
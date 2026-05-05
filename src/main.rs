use std::{sync::mpsc, thread};

struct ImageJob {
    id: char,
    filename: String
}

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let images = vec!["portrait.jpg", "lanscape.png", "logo.svg"];
        for i in images {
            let job = ImageJob{id: i.chars().nth(0).unwrap(), filename: i.into()};
            println!("Producer: found {}", job.filename);
            tx.send(job).unwrap();
        }
    });

    for job in rx {
        println!("Consumer: Resizing job #{} ({})", job.id, job.filename);
        let mut x = 0;
        for _ in 0..1_000_000 { x += 1 }
        println!("Consumer: Finished {}", job.filename);
    }
}

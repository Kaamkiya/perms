use std::env;
use std::fs::metadata;
use std::os::unix::fs::PermissionsExt;

fn get_perms(ch: char) -> String {
    match ch {
        '0' => "do nothing.",
        '1' => "execute only.",
        '2' => "write only.",
        '3' => "write and execute.",
        '4' => "read only.",
        '5' => "read and execute.",
        '6' => "read and write.",
        '7' => "read, write, and execute.",
        _ => "",
    }
    .to_string()
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        panic!("usage: perms [FILE]");
    }

    let dat = metadata(args[1].clone())?;
    let perms = dat.permissions();

    let octmode = format!("{:o}", perms.mode())
        .chars()
        .rev()
        .collect::<String>();

    let other_char = octmode.chars().nth(0).expect("Failed to get perms.");
    let group_char = octmode.chars().nth(1).expect("Failed to get perms.");
    let owner_char = octmode.chars().nth(2).expect("Failed to get perms.");

    let other_perms = get_perms(other_char);
    let group_perms = get_perms(group_char);
    let owner_perms = get_perms(owner_char);

    println!("Owner can {} ({})", owner_perms, owner_char);
    println!("Group can {} ({})", group_perms, group_char);
    println!("Others can {} ({})", other_perms, other_char);

    Ok(())
}

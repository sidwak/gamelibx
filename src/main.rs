mod cli;
mod lib_service;
mod models;

fn main() {
    //let all_data: UserData = read_user_data();
    //compute_sessions(&all_data);

    let _ = cli::run_app();
}

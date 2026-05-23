#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype,
    symbol_short, Env, String, Symbol, Vec,
};

// Struktur data attendance
#[contracttype]
#[derive(Clone, Debug)]
pub struct Attendance {
    id: u64,
    name: String,
    student_id: String,
    title: String,
    created_at: u64,
}

// Storage key
const ATTENDANCE_DATA: Symbol = symbol_short!("ATTEND");

// Nama event
const EVENT_TITLE: &str = "Build on Stellar Bootcamp - IPB University";

#[contract]
pub struct AttendanceContract;

#[contractimpl]
impl AttendanceContract {

    // Ambil semua data attendance
    pub fn get_attendance(env: Env) -> Vec<Attendance> {
        env.storage()
            .instance()
            .get(&ATTENDANCE_DATA)
            .unwrap_or(Vec::new(&env))
    }

    // Check in attendance
    pub fn check_in(
        env: Env,
        name: String,
        student_id: String,
    ) -> String {

        // 1. Ambil data attendance lama
        let mut attendances: Vec<Attendance> = env
            .storage()
            .instance()
            .get(&ATTENDANCE_DATA)
            .unwrap_or(Vec::new(&env));

        // 2. Cek apakah student_id sudah check in
        for i in 0..attendances.len() {
            let data = attendances.get(i).unwrap();

            if data.student_id == student_id {
                return String::from_str(
                    &env,
                    "Mahasiswa sudah melakukan attendance",
                );
            }
        }

        // 3. Buat data attendance baru
        let attendance = Attendance {
            id: env.prng().gen::<u64>(),
            name,
            student_id,
            title: String::from_str(&env, EVENT_TITLE),
            created_at: env.ledger().timestamp(),
        };

        // 4. Simpan ke vector
        attendances.push_back(attendance);

        // 5. Simpan ke storage
        env.storage()
            .instance()
            .set(&ATTENDANCE_DATA, &attendances);

        String::from_str(
            &env,
            "Attendance berhasil dicatat",
        )
    }

    // Hapus attendance berdasarkan id
    pub fn delete_attendance(
        env: Env,
        id: u64,
    ) -> String {

        // 1. Ambil data attendance
        let mut attendances: Vec<Attendance> = env
            .storage()
            .instance()
            .get(&ATTENDANCE_DATA)
            .unwrap_or(Vec::new(&env));

        // 2. Cari attendance berdasarkan id
        for i in 0..attendances.len() {

            if attendances.get(i).unwrap().id == id {

                // 3. Hapus data
                attendances.remove(i);

                // 4. Simpan ulang
                env.storage()
                    .instance()
                    .set(&ATTENDANCE_DATA, &attendances);

                return String::from_str(
                    &env,
                    "Attendance berhasil dihapus",
                );
            }
        }

        String::from_str(
            &env,
            "Attendance tidak ditemukan",
        )
    }
}

mod test;
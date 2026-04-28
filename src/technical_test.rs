// =============================================================================
//  TECHNICAL TEST 🦀  —  Leptos Edition
//  Edit file ini untuk menjawab soal-soal di bawah.
// =============================================================================

pub struct ExerciseResult {
    pub number:      usize,
    pub instruction: &'static str,
    pub passed:      bool,
}

pub fn run_tests() -> Vec<ExerciseResult> {
    vec![
        run(1,  "Deklarasikan variabel `output: i32` bernilai 10",           exercise_01()),
        run(2,  "Deklarasikan variabel `output: i32` bernilai 42",           exercise_02()),
        run(3,  "Deklarasikan variabel `output: i32` bernilai -7",           exercise_03()),
        run(4,  "Deklarasikan variabel `output: f64` bernilai 3.14",         exercise_04()),
        run(5,  "Deklarasikan variabel `output: &str` bernilai \"hello\"",   exercise_05()),
        run(6,  "Deklarasikan variabel `output: bool` bernilai true",        exercise_06()),
        run(7,  "Buat array [1, 2, 3] dan kembalikan jumlah elemennya (3)",  exercise_07()),
        run(8,  "Hitung 17 + 25, simpan ke `output: i32`",                  exercise_08()),
        run(9,  "Gabungkan \"Halo, \" + \"Dunia!\" → String",               exercise_09()),
        run(10, "Kembalikan true jika 42 adalah bilangan genap",             exercise_10()),
        run(11, "Kembalikan nilai terbesar antara 13 dan 37",                exercise_11()),
        run(12, "Hitung faktorial dari 5 (hasil: 120)",                      exercise_12()),
        run(13, "Balik string \"rust\" menjadi \"tsur\"",                    exercise_13()),
        run(14, "Hitung jumlah karakter pada \"leptos\" (hasil: 6)",         exercise_14()),
        run(15, "Cek apakah \"katak\" adalah palindrom (true)",              exercise_15()),
        run(16, "FizzBuzz: kembalikan \"FizzBuzz\" untuk angka 15",          exercise_16()),
        run(17, "Hitung jumlah semua elemen [1,2,3,4,5] (hasil: 15)",       exercise_17()),
        run(18, "Temukan nilai terkecil dalam [9,3,7,1,5] (hasil: 1)",      exercise_18()),
        run(19, "Hitung 2 pangkat 8 (hasil: 256)",                           exercise_19()),
        run(20, "Kembalikan bilangan Fibonacci ke-7 (hasil: 13)",            exercise_20()),
        run(21, "Cek apakah 97 adalah bilangan prima (true)",                exercise_21()),
        run(22, "Urutkan [5,2,8,1,9] secara ascending → [1,2,5,8,9]",      exercise_22()),
        run(23, "Ubah \"hello world\" menjadi huruf kapital semua",          exercise_23()),
        run(24, "Hitung jumlah vokal dalam \"rustacean\" (hasil: 4)",        exercise_24()),
    ]
}

fn run(number: usize, instruction: &'static str, passed: bool) -> ExerciseResult {
    ExerciseResult { number, instruction, passed }
}

// ===========================================================================
//  SOAL-SOAL — Edit bagian antara ">>> Tulis jawabanmu" dan "End of Answer"
// ===========================================================================

fn exercise_01() -> bool {
    // ? Instruksi: Deklarasikan variabel `output` bertipe i32 dengan nilai 10
    // >>> Tulis jawabanmu di bawah ini

    let output: i32 = 0;

    // --- End of Answer ---
    output == 10
}

fn exercise_02() -> bool {
    // ? Instruksi: Deklarasikan variabel `output` bertipe i32 dengan nilai 42
    // >>> Tulis jawabanmu di bawah ini

    let output: i32 = 0;

    // --- End of Answer ---
    output == 42
}

fn exercise_03() -> bool {
    // ? Instruksi: Deklarasikan variabel `output` bertipe i32 dengan nilai -7
    // >>> Tulis jawabanmu di bawah ini

    let output: i32 = 0;

    // --- End of Answer ---
    output == -7
}

fn exercise_04() -> bool {
    // ? Instruksi: Deklarasikan variabel `output` bertipe f64 dengan nilai 3.14
    // >>> Tulis jawabanmu di bawah ini

    let output: f64 = 0.0;

    // --- End of Answer ---
    (output - 3.14).abs() < 1e-9
}

fn exercise_05() -> bool {
    // ? Instruksi: Deklarasikan variabel `output: &str` dengan nilai "hello"
    // >>> Tulis jawabanmu di bawah ini

    let output: &str = "";

    // --- End of Answer ---
    output == "hello"
}

fn exercise_06() -> bool {
    // ? Instruksi: Deklarasikan variabel `output: bool` dengan nilai true
    // >>> Tulis jawabanmu di bawah ini

    let output: bool = false;

    // --- End of Answer ---
    output == true
}

fn exercise_07() -> bool {
    // ? Instruksi: Buat array [1, 2, 3] dan kembalikan jumlah elemennya (3)
    // >>> Tulis jawabanmu di bawah ini

    let output: usize = 0;

    // --- End of Answer ---
    output == 3
}

fn exercise_08() -> bool {
    // ? Instruksi: Hitung 17 + 25, simpan hasilnya ke `output: i32`
    // >>> Tulis jawabanmu di bawah ini

    let output: i32 = 0;

    // --- End of Answer ---
    output == 42
}

fn exercise_09() -> bool {
    // ? Instruksi: Gabungkan "Halo, " dan "Dunia!" menjadi satu String
    // >>> Tulis jawabanmu di bawah ini

    let output = String::new();

    // --- End of Answer ---
    output == "Halo, Dunia!"
}

fn exercise_10() -> bool {
    // ? Instruksi: Kembalikan true jika angka 42 adalah bilangan genap
    // >>> Tulis jawabanmu di bawah ini

    let output: bool = false;

    // --- End of Answer ---
    output == true
}

fn exercise_11() -> bool {
    // ? Instruksi: Kembalikan nilai terbesar antara 13 dan 37
    // >>> Tulis jawabanmu di bawah ini

    let output: i32 = 0;

    // --- End of Answer ---
    output == 37
}

fn exercise_12() -> bool {
    // ? Instruksi: Hitung faktorial dari 5 (jawaban: 120)
    // >>> Tulis jawabanmu di bawah ini

    let output: u64 = 0;

    // --- End of Answer ---
    output == 120
}

fn exercise_13() -> bool {
    // ? Instruksi: Balik string "rust" → "tsur"
    // >>> Tulis jawabanmu di bawah ini

    let output = String::new();

    // --- End of Answer ---
    output == "tsur"
}

fn exercise_14() -> bool {
    // ? Instruksi: Hitung jumlah karakter dalam string "leptos"
    // >>> Tulis jawabanmu di bawah ini

    let output: usize = 0;

    // --- End of Answer ---
    output == 6
}

fn exercise_15() -> bool {
    // ? Instruksi: Cek apakah "katak" adalah palindrom → true
    // >>> Tulis jawabanmu di bawah ini

    let output: bool = false;

    // --- End of Answer ---
    output == true
}

fn exercise_16() -> bool {
    // ? Instruksi: FizzBuzz — kembalikan "FizzBuzz" untuk angka 15
    // >>> Tulis jawabanmu di bawah ini

    let output = String::new();

    // --- End of Answer ---
    output == "FizzBuzz"
}

fn exercise_17() -> bool {
    // ? Instruksi: Hitung jumlah semua elemen dalam [1, 2, 3, 4, 5]
    // >>> Tulis jawabanmu di bawah ini

    let output: i32 = 0;

    // --- End of Answer ---
    output == 15
}

fn exercise_18() -> bool {
    // ? Instruksi: Temukan nilai terkecil dalam [9, 3, 7, 1, 5]
    // >>> Tulis jawabanmu di bawah ini

    let output: i32 = 0;

    // --- End of Answer ---
    output == 1
}

fn exercise_19() -> bool {
    // ? Instruksi: Hitung 2 pangkat 8 (2^8 = 256)
    // >>> Tulis jawabanmu di bawah ini

    let output: u32 = 0;

    // --- End of Answer ---
    output == 256
}

fn exercise_20() -> bool {
    // ? Instruksi: Kembalikan bilangan Fibonacci ke-7 (hasil: 13)
    // >>> Tulis jawabanmu di bawah ini

    let output: u64 = 0;

    // --- End of Answer ---
    output == 13
}

fn exercise_21() -> bool {
    // ? Instruksi: Cek apakah 97 adalah bilangan prima → true
    // >>> Tulis jawabanmu di bawah ini

    let output: bool = false;

    // --- End of Answer ---
    output == true
}

fn exercise_22() -> bool {
    // ? Instruksi: Urutkan [5, 2, 8, 1, 9] secara ascending
    // >>> Tulis jawabanmu di bawah ini

    let mut v = vec![5_i32, 2, 8, 1, 9];
    let output = v;

    // --- End of Answer ---
    output == vec![1, 2, 5, 8, 9]
}

fn exercise_23() -> bool {
    // ? Instruksi: Ubah "hello world" menjadi huruf kapital semua
    // >>> Tulis jawabanmu di bawah ini

    let output = String::new();

    // --- End of Answer ---
    output == "HELLO WORLD"
}

fn exercise_24() -> bool {
    // ? Instruksi: Hitung jumlah huruf vokal dalam "rustacean"
    // >>> Tulis jawabanmu di bawah ini

    let output: usize = 0;

    // --- End of Answer ---
    output == 4
}

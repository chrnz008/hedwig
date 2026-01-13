// use crate::win32;
use csv::Reader;
use std::env::consts;

pub mod win32;

fn main() {
    //the default reader ignore header i.e the first record
    let mut rdr = Reader::from_path("hedwig.csv").expect("please provide a csv file");
    let ostype = consts::OS;

    for result in rdr.records() {

        let record = result.unwrap();
        let curros = record.get(2).unwrap();

        match curros {
            "linux" | "unix" if curros == ostype => {
                todo!();
            }
            "windows" if curros == ostype => {
                win32::symlinkactionwin32(record.get(0).unwrap(),record.get(1).unwrap());
            }
            _ => continue,
        }
    }
}

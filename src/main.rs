use std::{clone, collections::HashMap, error::Error, fs, hash::Hash, io};

#[derive(Debug, PartialEq, Clone, Eq)]
struct db_item(u32, Vec<u8>);

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct db<db_item> {
    data: Vec<db_item>,
    offset: index_offset,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct index_offset {
    id_to_offset: HashMap<u32, usize>,
}

impl index_offset {
    fn new() -> Self {
        index_offset {
            id_to_offset: HashMap::new(),
        }
    }
}


impl db<db_item> {

    fn init() -> Self {
        db { data: Vec::new(), offset: index_offset::default() }
    }

    

    fn set(&mut self, data: db_item) -> Result<(), io::Error> {

        let cloned_data = data.clone();
        self.data.push(cloned_data);
        let result = self.write_to_file(data.1);

        //calculate offset and store it
        let offset = self.calculate_bytes_offset(data.0);
        println!("Calculated offset for id {}: {}", data.0, offset);

        self.offset.id_to_offset.insert(data.0, offset);

        println!("Index offset updated: {:?}", self.offset);

        result
    }

    //find item by offset in index_offset and return the item
    fn get(&mut self, id: u32) {
        //first find the offset in index_offset
        let offset = self.offset.id_to_offset.get(&id);

        println!("Offset found....: {:?}", offset);

        //retrieve item that correspoinds to the offset in the data vector without a for loop
        
        
    }

    fn delete(&mut self, id: u32) {
        self.data.retain(|item| item.0 != id);
    }

    fn write_to_file(&mut self, data: Vec<u8>) -> Result<(), io::Error> {
        fs::write("output.txt", data)
    }

    //get offset, number of bytes already existing in the file
    fn calculate_bytes_offset(&self, id: u32) -> usize {
        let mut offset = 0;
        for item in &self.data {
            if item.0 == id {
                break;
            }
            offset += item.1.len();
        }
        offset
    }

    // fn calculate_bytes_offset(&self) -> usize {

    // }
}

fn main() {
    let mut database = db::init();

    //store items but strings as bytes
    let item1 = db_item(1, b"Hello, World!".to_vec());
    let item2 = db_item(2, b"Rust is awesome!".to_vec());
    let item3 = db_item(3, b"Database example.".to_vec());
    database.set(item1).unwrap();
    database.set(item2).unwrap();
    database.set(item3).unwrap();

    database.get(2);
}

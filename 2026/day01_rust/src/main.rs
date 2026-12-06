use std::fs::read_to_string;
use std::collections::HashMap;

fn main() {
    //let filename="test1.txt";
    let filename="input.txt";

    //let max=true;
    let max=false;

    let mut nb_elements = HashMap::new();

    for line in read_to_string(filename).unwrap().lines() {
        //println!("line={}",line.to_string());
        let key=line.to_string();
        if nb_elements.contains_key(key.as_str()){
            let val=nb_elements.get(key.as_str()).unwrap();
            nb_elements.insert(key,val+1);
        } else {
            nb_elements.insert(key,1);
        }
    }

    println!("res: {:?}",nb_elements);

    let mut n=0u64;
    let nb_elements2 = nb_elements.clone();
    
    let mut v_key: Vec<String> = Vec::new();
    let mut v_value: Vec<u64> = Vec::new();

    loop {

        let mut max_value=0u64;
        let mut max_key="".to_string();

        for (key, value) in &nb_elements2 {
            if !v_key.contains(key) && ((max && *value>max_value) || 
                    (!max && (max_value==0 ||*value<max_value))) {
                max_key=key.to_string();
                max_value=*value;
            }
        }

        if max_value>0{
            v_key.push(max_key.clone());
            v_value.push(max_value);
            let n2=max_key.parse::<u64>().unwrap();
            if v_key.len()==1 {
                n=n2;
            } else {
                n*=n2;
            }
            if v_key.len()>=3{
                break;
            }
        } else {
            break;
        }


    }

    println!("res2: {:?} ; {:?} ; {}",v_key, v_value, n);

}

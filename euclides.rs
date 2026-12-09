fn main(){
    let nums = (2,6);
    println!("{}",mcd(nums.0, nums.1));
}

fn mcd(mut a:i32,mut b:i32)-> i32 {
    while b != 0 {
        let temporal = b;
        b = a % b;
        a = temporal;
    }
    a.abs() 
}

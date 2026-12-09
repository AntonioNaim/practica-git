fn main(){
    let nums = (2,6);
    println!("{}",mcd(nums.0, nums.1));
}
fn mcd(mut a:i32,mut b:i32)-> i32 {
    while b != 0 {
        let temp = b;
        b = a % b;
        a = temp;
    }
    a.abs()             // MCD Siempre en positivo en rama-a (De paso he arreglado un error en el return)
}

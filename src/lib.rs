use wasm_bindgen::prelude::*;
#[wasm_bindgen]
pub fn calculate_pi(iterations:i32)->f64{
    let mut sum = 0.0;
    for i in 0..iterations{
        let term =1.0/(2.0*i as f64 + 1.0);
        if i %2 ==0{
            sum+=term;
        }else{
            sum-=term;
        }
    }
    sum*4.0
}
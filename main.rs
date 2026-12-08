fn main() {
  function();
}

fn function() {
  let x: i32 = 10;
  let y: i32 = 6;

  {
    let y = 5; // Inner 'y' scope
    println!("Test 1: {x},{y}"); // Test 1: 10,5
  }

  println!("Test 2: {x},{y}"); // Test 2: 10,6
}

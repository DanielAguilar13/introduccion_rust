fn main() {
    // Tipos básicos
    let entero: i32 = 42;
    let flotante: f64 = 3.14;
    let booleano: bool = true;
    let caracter: char = 'a';

    // Compuestos
    let tupla: (i32, f64, char) = (42, 3.14, 'a');
    let array: [i32; 3] = [1, 2, 3];

    // Operaciones básicas
    let suma = 10 + 5;
    let resta = 10 - 5;
    let producto = 10 * 5;
    let division = 10.0 / 5.0;
    let modulo = 10 % 3;

    // ---------- Impresiones ----------
    println!("Entero: {}", entero);
    println!("Flotante: {}", flotante);
    println!("Booleano: {}", booleano);
    println!("Caracter: {}", caracter);

    // Tupla y array (Debug con {:?})
    println!("Tupla: {:?}", tupla);
    println!("Array: {:?}", array);

    // Resultados de operaciones
    println!("Suma: {}", suma);
    println!("Resta: {}", resta);
    println!("Producto: {}", producto);
    println!("División real: {:.2}", division); // 2 decimales
    println!("Módulo: {}", modulo);

    // Formatos de impresión
    println!("Decimal: {}", 255);
    println!("Hex: {:x}", 255);
    println!("Binario: {:b}", 255);
    println!("Con ancho fijo (5): {:>5}", 42);
    println!("Con ceros al frente: {:05}", 42);
}


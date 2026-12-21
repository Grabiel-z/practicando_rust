/*Objetivo
Crear un pequeño programa que permita almacenar y consultar información de productos.
Requisitos
1. Crear un array con 5 precios de productos.
2. Crear un Vec con los nombres de 5 productos.
3. Utilizar un ciclo for para recorrer los productos.
4. Mostrar cada producto junto con su precio correspondiente.
5. Calcular el precio total de todos los productos mediante una función.
6. Devolver el total desde esa función y mostrarlo en main(). */

fn total(precios:[i32; 5])->i32{
    let mut total = 0;
    for i in precios{
        total += i;
    }
    total
}
fn main() {
    let precios:[i32; 5] = [2,4,6,8,10];
    let productos:Vec<&str> = vec!["guarana","pepsi","inka cola", "coca cola", "licor"];
    let precio_total = total(precios);
    println!("precio total de todos los productos {precio_total}");

    //notamental, en vez de 0..5 podemos hacer 0..productos.len() y esto tomara el valor de lo que tenga en productos y contara por ambos, osea si en productos en vez de 5 elementos hay 4 , seria como poner 0..4 y si hay otro q no cumple y lo mencionamos dentro del for no tirara un error indicando eso. pero igual ejecutara los otros.
    for i in 0..5{
        println!("Producto: {} | Precio: {}", productos[i], precios[i]);
    }

}

// EJERCICIO 2: ANALIZADOR DE NÚMEROS
// Objetivo: analizar los números del 1 al 20 y clasificarlos como pares o impares.
//
// Requisitos:
// 1. Crear una función es_par() que reciba un número y devuelva un bool.
// 2. Utilizar un ciclo for para recorrer los números del 1 al 20.
// 3. Utilizar match para identificar si cada número es par o impar.
// 4. Utilizar contadores mutables para contabilizar pares e impares.
// 5. Mostrar la clasificación de cada número.
// 6. Mostrar un resumen con el total de números pares e impares.

fn es_par(numero : i32)-> bool{
    numero % 2 == 0
}
fn main() {
    let mut pares = 0;
    let mut impares = 0;

    for numero in 1..=20{
        let resultado = es_par(numero);
        match resultado {
            true => {pares +=1; println!("{numero} es parte de los numeros pares");} 
            false => {impares +=1; println!("{numero} es parte de los numeros impares");}
        }
    }
    println!("en total hay esta cantidad de numero pares {pares}");
    println!("en total hay esta cantidad de numero impares {impares}");

}

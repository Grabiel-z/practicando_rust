// Ejercicio 1: Sistema de calificaciones.
// Consistía en declarar tres notas, calcular el promedio con
// `calcular_promedio` y clasificar al estudiante: desaprobado (< 11),
// regular (desde 11 hasta menos de 15) o excelente (desde 15).

fn calcular_promedio(nota_1: i32, nota_2: i32 ,nota_3: i32)-> i32{
 let  resultado = (nota_1 + nota_2 + nota_3) / 3;
 resultado
}
fn main() { 
//ejercicio 1
let nota_1: i32 = 11;
let nota_2: i32 = 11;
let nota_3: i32 = 11;
let resultado = calcular_promedio(nota_1,nota_2,nota_3);

if resultado < 11 {
    println!("Estas desaprobado")
}else if resultado < 15{
    println!("Eres un promedio regular")
} else {
    println!("Eres un promedio Excelente")
}

}

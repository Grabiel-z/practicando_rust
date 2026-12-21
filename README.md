# Laboratorio de Rust

## Recapitulación de ejercicios

### Ejercicio 1: Sistema de calificaciones

Se practicó declarar variables enteras para las notas, definir y llamar una función con parámetros y devolver su resultado. También se usaron `if` y `else if` para clasificar el promedio como desaprobado, regular o excelente, y `println!` para mostrar el estado. Como las notas y el promedio son `i32`, la división descarta la parte decimal.

### Ejercicio 2: Analizador de números

Se practicó crear una función que devuelve `bool`, usar el operador módulo (`%`) para comprobar si un número es par, recorrer un rango inclusivo con `for` y clasificar cada resultado con `match`. Se usaron contadores mutables para llevar el total de pares e impares.

### Ejercicio 3: Productos y precios

Se practicó guardar precios en un array de tamaño fijo y nombres en un `Vec`, recorrer ambas colecciones mediante índices y mostrar sus elementos relacionados. Una función recibe el array, suma los precios y devuelve el total a `main`.

### Ejercicio 4: Gestión de inventario

Se practicó modelar datos con un `struct`, definir estados posibles con un `enum` y guardar varios productos en un `Vec`. Un ciclo `for` recorre los productos y `match` convierte cada estado en el mensaje que se muestra junto con sus datos.

### Ejercicio 5: Sistema de gestión de inventario

Se integraron `struct`, `enum` y `Vec` para representar un inventario. Se practicó pasar el inventario a funciones mediante referencias, calcular el valor de cada producto usando precio por stock, acumular totales y devolver varias estadísticas en una tupla. El programa recorre el inventario, clasifica los estados con `match` y muestra un reporte final.

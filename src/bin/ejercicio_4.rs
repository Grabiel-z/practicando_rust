/*
Ejercicio 4: Gestión de inventario
Nivel intermedio


Objetivo
Crear un programa que permita representar productos mediante estructuras y controlar sus estados mediante enumeraciones.
1. Requisitos
A. Crear un struct Producto

Cada producto debe tener:
- Nombre.
- Precio.
- Cantidad en stock.
B. Crear un enum EstadoProducto

Debe representar tres posibles estados:
- Disponible.
- Agotado.
- Pocas unidades.
C. Crear productos

Debes crear al menos 4 productos, cada uno con sus propios datos y estado.

D. Utilizar un Vec

Almacena los productos dentro de un vector.

E. Recorrer los productos

Utiliza for para mostrar la información de cada producto.

F. Utilizar match

Evalúa el estado de cada producto y muestra un mensaje según corresponda.
*/





struct Producto{
    nombre:String,
    precio:i32,
    stock:i32,
    estado:EstadoProducto,
}
enum EstadoProducto{
    Disponible,
    Agotado,
    PocasUnidades,
}
fn main() {
    let productos = vec![
        Producto{
            nombre: String::from("Pepsi"),
            precio: 2,
            stock:100,
            estado: EstadoProducto::Disponible,
        },
        Producto{
            nombre: String::from("inka_cola"),
            precio: 4,
            stock:50,
            estado: EstadoProducto::PocasUnidades,
        },
        Producto{
            nombre: String::from("coca_cola"),
            precio: 4,
            stock:30,
            estado: EstadoProducto::PocasUnidades,
        },
        Producto{
            nombre: String::from("agua"),
            precio: 1,
            stock:220,
            estado: EstadoProducto::Disponible,
        },
         Producto{
            nombre: String::from("licor"),
            precio: 100,
            stock:0,
            estado: EstadoProducto::Agotado,
        },
    ];

    for i in &productos{
        let estado_texto = match &i.estado{
            EstadoProducto::Disponible => "Disponible",
            EstadoProducto::PocasUnidades => "Pocas Unidades",
            EstadoProducto::Agotado => "Agotado",
            
        };
        println!("Nombre: {} | Precio: {} | Stock: {} | Estado Del Producto: {}", i.nombre, i.precio, i.stock, estado_texto);
    }
}

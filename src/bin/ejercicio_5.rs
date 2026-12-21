/*
Ejercicio 5: Sistema de gestión de inventario
Mini proyecto integrador

1. Objetivo
Crear un sistema de inventario que permita registrar productos, consultar sus estados y calcular el valor total del inventario.
2. Requisitos
A. Estructuras
Utiliza tu struct Producto, con:
- Nombre.
- Precio.
- Stock.
- Estado del producto.
Utiliza tu enum EstadoProducto, con:
- Disponible.
- Agotado.
- Pocas unidades.
B. Registrar productos
- Crea un Vec<Producto>.
- Registra al menos 6 productos.
- Cada producto debe tener diferentes precios, cantidades y estados.
C. Mostrar inventario
Utiliza for para recorrer los productos y mostrar:
- Nombre.
- Precio.
- Stock.
- Estado (utilizando match).
D. Calcular valor del inventario
Crea una función que:
- Reciba el inventario mediante una referencia.
- Recorra todos los productos.
- Calcule el valor de cada producto multiplicando precio por stock.
- Acumule el valor total.
- Devuelva el resultado.
E. Estadísticas del inventario
Calcula y muestra:
- Cantidad de productos disponibles.
- Cantidad de productos agotados.
- Cantidad de productos con pocas unidades.
- Cantidad total de unidades en stock.
F. Reporte final
Muestra un resumen con todas las estadísticas y el valor total del inventario.
*/

struct Producto {
    nombre: String,
    precio: i32,
    stock: i32,
    estado: EstadoProducto,
}
enum EstadoProducto {
    Disponible,
    Agotado,
    PocasUnidades,
}

fn calcular_total(productos: &Vec<Producto>) -> i32 {
    let mut total = 0;
    for producto in productos {
        let precio_total_producto: i32 = producto.precio * producto.stock;
        total += precio_total_producto;
    }
    total
}

fn calcular_estadisticas(productos: &Vec<Producto>) -> (i32, i32, i32, i32) {
    let mut disponibles = 0;
    let mut agotados = 0;
    let mut pocas_unidades = 0;
    let mut unidades_totales = 0;

    for producto in productos {
        match &producto.estado {
            EstadoProducto::Disponible => {
                disponibles += 1;
            }
            EstadoProducto::Agotado => {
                agotados += 1;
            }
            EstadoProducto::PocasUnidades => {
                pocas_unidades += 1;
            }
        }
        unidades_totales += producto.stock;
    }

    (disponibles, agotados, pocas_unidades, unidades_totales)
}

fn main() {
    let productos = vec![
        Producto {
            nombre: String::from("Pepsi"),
            precio: 2,
            stock: 100,
            estado: EstadoProducto::Disponible,
        },
        Producto {
            nombre: String::from("inka_cola"),
            precio: 5,
            stock: 50,
            estado: EstadoProducto::PocasUnidades,
        },
        Producto {
            nombre: String::from("coca_cola"),
            precio: 4,
            stock: 30,
            estado: EstadoProducto::PocasUnidades,
        },
        Producto {
            nombre: String::from("agua"),
            precio: 1,
            stock: 220,
            estado: EstadoProducto::Disponible,
        },
        Producto {
            nombre: String::from("licor"),
            precio: 100,
            stock: 0,
            estado: EstadoProducto::Agotado,
        },
        Producto {
            nombre: String::from("vino"),
            precio: 200,
            stock: 0,
            estado: EstadoProducto::Agotado,
        },
    ];
    let valor_inventario = calcular_total(&productos);
    let (disponibles, agotados, pocas_unidades, unidades_totales) =calcular_estadisticas(&productos);

    for i in &productos {
        let estado_texto = match &i.estado {
            EstadoProducto::Disponible => "Disponible",
            EstadoProducto::PocasUnidades => "Pocas Unidades",
            EstadoProducto::Agotado => "Agotado",
        };
        println!(
            "Nombre: {} | Precio: {} | Stock: {} | Estado Del Producto: {}",
            i.nombre, i.precio, i.stock, estado_texto
        );
    }
    println!("\n========== REPORTE FINAL ==========");
    println!("Productos disponibles: {disponibles}");
    println!("Productos agotados: {agotados}");
    println!("Productos con pocas unidades: {pocas_unidades}");
    println!("Total de unidades en stock: {unidades_totales}");
    println!("Valor total del inventario: {valor_inventario}");
    println!("===================================");
}

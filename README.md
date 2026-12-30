# mdcheck

Revisa los enlaces locales de un README antes de subirlo. Sirve para encontrar capturas que cambiaste de carpeta o guías que ya no existen.

```sh
cargo run -- README.md
cargo run -- ../mi-proyecto
```

Si falta una imagen, imprime el archivo, la línea y el destino.

```text
README.md:8  capturas/inicio.png
Enlaces locales: 5 | Rotos: 1
```

Busca en archivos `.md`, también en subcarpetas. Resuelve cada ruta desde el archivo que la menciona. No hace peticiones de red.

Solo revisa enlaces e imágenes en línea con rutas relativas. Omite anclas, referencias por etiqueta y bloques de código comunes. No valida el nombre de las secciones ni implementa toda la sintaxis de Markdown.

Devuelve 0 si todo existe, 1 si hay enlaces rotos y 2 si no pudo leer una ruta. Pruebas con `cargo test`.

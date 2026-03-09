# Kurt Browser

A toy web browser in Rust. (minimal childish implementation)  
HTML parser, CSS parser, layout engine, renderer.

![スクリーンショット 2022-09-25 13 46 18](https://user-images.githubusercontent.com/71201308/192128809-f01c77ff-7f4e-41c0-8010-6e4058a7627d.png)

## Deps

- paint: [GTK](https://github.com/gtk-rs/gtk4-rs)
- JavaScript Engine: [Glasper](https://github.com/Ubugeeei/Glasper) (my scratch implementation)

## Usage

1. install system deps

   - gtk4
   - gnome-icon-theme

2. install toolchains with `mise`

   ```sh
   mise install
   ```

3. edit your html, css (`./example`)

4. start the browser and sample server (`localhost:3000`)
   ```sh
   mise run dev
   ```

5. access the sample pages
   - `http://localhost:3000`
   - `http://localhost:3000/scroll`
   - `http://localhost:3000/js`
   - `http://localhost:3000/rich`

6. run individual tasks when needed
   ```sh
   mise run browser
   mise run server
   mise run fmt
   mise run lint
   mise run check
   mise run test
   ```

https://user-images.githubusercontent.com/71201308/192105049-58ac6b20-a343-44fb-9f70-1535bf554fb3.mov

7. stop a background sample server left behind by a crashed `dev` session
   ```sh
   mise run stop
   ```

---

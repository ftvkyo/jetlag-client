import init, { App, InputUpdate, PointerData } from "./pkg/sidney_website.js";
// import wasmUrl from "./pkg/sidney_website_bg.wasm?url";
import { type CustomCommand, type Font, HTMLRenderer, type ImageCommand, type RenderCommand } from "rust_clay/assets/html_renderer.js";

type ImageData = {
    source: string
}

type InputData = {
    t: 'INPUT';
    inputType: string;
    hint: string;
    value: string;
}

type CustomData = InputData

type RendererOutput = {
    renderCommands: RenderCommand<ImageData, CustomData>[],
    deleted: number[],
    updatedPersistentValues?: {}
}

// type InputUpdate = {
//     // Id of the updated element
//     id: number;

//     // New value of the input
//     value: string
// }

const state = {
    mousePositionXThisFrame: 0,
    mousePositionYThisFrame: 0,
    mouseWheelXThisFrame: 0,
    mouseWheelYThisFrame: 0,
    touchDown: false,
    mouseDown: false,
    mouseDownThisFrame: false,
    keyPressesThisFrame: [] as string[],
    inputUpdates: [] as InputUpdate[],
}

class AppHTMLRenderer extends HTMLRenderer<ImageData> {


    renderImage(renderCommand: ImageCommand<ImageData>, element: HTMLImageElement): void {

        (element as HTMLImageElement).src = renderCommand.config.source;
    }

    renderCustom(renderCommand: CustomCommand<CustomData>, e: HTMLElement): void {
        switch(renderCommand.config.t){
            case "INPUT":
                let input = document.createElement("input");
                input.type = renderCommand.config.inputType
                input.value = renderCommand.config.value
                input.style.width = "100%"
                input.addEventListener("input", _ => state.inputUpdates.push(new InputUpdate(renderCommand.id, input.value)))
                e.appendChild(input)
        }
    }

}

const fonts: Font[] = [
    {
        fontFamily: '"Segoe UI", sans-serif',
        fontClass: [],
        fontStyleMod: (e, c, f) => {}
    },
    {
        fontFamily: '"Maple Mono"',
        fontClass: [],
        fontStyleMod: (e, c, f) => {
            // e.style.color = c
            // e.style.textShadow = `0 0 7px #fff, 0 0 7px #fff, 0 0 15px #fff, 0 0 30px ${c}, 0 0 52px ${c}`
        }
    },
    {
        fontFamily: 'NasinNanpa',
        fontClass: ['glow'],
        fontStyleMod: (e, c, f) => {
            e.style.color = '#fff'
            e.style.textShadow = `0 0 7px #fff, 0 0 10px #fff, 0 0 15px #fff, 0 0 30px ${c}, 0 0 52px ${c}`
        }
    },
]



const htmlRoot = document.getElementById('app')!;
const canvasRoot = document.body.appendChild(document.createElement('canvas'));
const canvasContext = canvasRoot.getContext("2d")!;

htmlRoot.style.display = 'block';
canvasRoot.style.display = 'none';

const tmp = document.createElement("DIV");
const htmlRenderer = new AppHTMLRenderer(htmlRoot, tmp, canvasContext, fonts);


function renderLoop(currentTime: number, lastTime: number, r: App){

    const pointerData = new PointerData();
    pointerData.is_mouse_down = state.mouseDown;
    pointerData.is_touch_down = state.touchDown;
    pointerData.mouse_position_x = state.mousePositionXThisFrame;
    pointerData.mouse_position_y = state.mousePositionYThisFrame;
    pointerData.mouse_wheel_x = state.mouseWheelXThisFrame;
    pointerData.mouse_wheel_y = state.mouseWheelYThisFrame;

    const delta_time = currentTime - lastTime

    const renderResult = r.clay_render(window.innerWidth, window.innerHeight, pointerData, state.keyPressesThisFrame, state.inputUpdates, delta_time) as RendererOutput;
    
    htmlRenderer.renderHtml(renderResult.renderCommands, renderResult.deleted.map(v => v?.toString()));

    if('updatedPersistentValues' in renderResult){
        localStorage.setItem('rustValues', JSON.stringify(renderResult.updatedPersistentValues));
    }

    state.keyPressesThisFrame = []
    state.inputUpdates = []
    state.mouseWheelXThisFrame = 0;
    state.mouseWheelYThisFrame = 0;


    requestAnimationFrame(t => renderLoop(t, currentTime, r));
}


let zeroTimeout: number | undefined = undefined;

document.addEventListener("wheel", (event) => {
    state.mouseWheelXThisFrame = event.deltaX * -0.1;
    state.mouseWheelYThisFrame = event.deltaY * -0.1;
    // clearTimeout(zeroTimeout);
    // zeroTimeout = setTimeout(() => {
    //     state.mouseWheelXThisFrame = 0;
    //     state.mouseWheelYThisFrame = 0;
    // }, 10);
});

function handleTouch (event: TouchEvent) {
    if (event.touches.length === 1) {
        state.touchDown = true;
        let target: HTMLElement | null = event.target as HTMLElement;
        let scrollTop = 0;
        let scrollLeft = 0;
        while (target) {
            scrollLeft += target.scrollLeft;
            scrollTop += target.scrollTop;
            target = target.parentElement;
        }
        state.mousePositionXThisFrame = (event.changedTouches[0]?.pageX ?? 0) + scrollLeft;
        state.mousePositionYThisFrame = (event.changedTouches[0]?.pageY ?? 0) + scrollTop;
    }
}

document.addEventListener("touchstart", handleTouch);
document.addEventListener("touchmove", handleTouch);
document.addEventListener("touchend", () => {
    state.touchDown = false;
    state.mousePositionXThisFrame = 0;
    state.mousePositionYThisFrame = 0;
})

document.addEventListener("mousemove", (event) => {
    let target: HTMLElement | null = event.target as HTMLElement;
    let scrollTop = 0;
    let scrollLeft = 0;
    while (target) {
        scrollLeft += target.scrollLeft;
        scrollTop += target.scrollTop;
        target = target.parentElement;
    }
    state.mousePositionXThisFrame = event.x + scrollLeft;
    state.mousePositionYThisFrame = event.y + scrollTop;
});

document.addEventListener("mousedown", (event) => {
    state.mouseDown = true;
    state.mouseDownThisFrame = true;
});

document.addEventListener("mouseup", (event) => {
    state.mouseDown = false;
});

document.addEventListener("keydown", (event) => {

    state.keyPressesThisFrame.push(event.key)

});

await init()

const localStorageItems = localStorage.getItem('rustValues');

const deserialized = !!localStorageItems ? JSON.parse(localStorageItems) : {
    token: '',
    refresh_token: '',
    is_dirty: true
}

const app = new App(deserialized)
app.set_measure_text(htmlRenderer.makeMeasureText())

// clay_init(measureText)
const now = Date.now();
renderLoop(now, now, app)  

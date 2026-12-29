import * as Json from "@moq/json";
import * as Moq from "@moq/net";
import type { BorrowedConnection } from "@moq-demos/ui/embed";
import { AssetLoader } from "./assets.ts";
import { CameraController } from "./camera.ts";
import { StageRenderer } from "./renderer.ts";
import { decodeState, type Manifest, manifestSchema, type Status, statusSchema } from "./wire.ts";

export { AssetLoader, sha256, validateAsset } from "./assets.ts";
export { CameraController, compose, slerp } from "./camera.ts";
export { StageRenderer } from "./renderer.ts";
export type {
	AssetRef,
	Box,
	Camera,
	Control,
	Entity,
	Manifest,
	StateCamera,
	StateEntity,
	StateFrame,
	Status,
	Transform,
} from "./wire.ts";
export { controlSchema, decodeState, encodeState, manifestSchema, statusSchema } from "./wire.ts";

export const DEFAULT_BROADCAST = "stage/bay";

export interface StageOptions {
	broadcast?: string | Moq.Path.Valid;
	canvas?: HTMLCanvasElement;
}

/** Stage owns its subscriptions and GPU resources. The host owns its connection. */
export class Stage {
    readonly broadcast:Moq.Signals.Signal<Moq.Path.Valid>;
    readonly stats={stateBytes:0,stateKbps:0,mediaKbps:0,assetBytes:0};
    readonly #effects=new Moq.Signals.Effect();
    #camera?:CameraController;
    #renderer?:StageRenderer;
    #status?:Status;
    #message="Connecting…";
    #assetWarning="";
    #since=performance.now();
    #lastBytes=0;

    constructor(connection:BorrowedConnection,options:StageOptions={}){
        this.broadcast=new Moq.Signals.Signal(Moq.Path.from(options.broadcast??DEFAULT_BROADCAST));
        this.#effects.run(effect=>{
            const origin=effect.get(connection.origin);
            const status=effect.get(connection.status);
            this.#message=status==="connecting"?"Connecting…":"Relay offline";
            if(!origin||status!=="connected")return;
            const following=origin.follow(effect.get(this.broadcast));
            effect.cleanup(()=>following.close());
            effect.run(session=>{
                const active=session.get(following.active);
                this.#message="Producer offline";
                if(!active)return;
                this.#message="Waiting for manifest…";
                const manifests=new Json.Snapshot.Consumer({track:active.track("manifest"),schema:manifestSchema,priority:3});
                const statuses=new Json.Snapshot.Consumer({track:active.track("status"),schema:statusSchema,priority:2});
                const state=active.track("state").subscribe({ranges:[{start:{live:{min:Moq.Clock.Duration.ZERO,max:Moq.Clock.Duration.secs(1)}},priority:3}]}).ordered();
                let loader:AssetLoader|undefined;
                session.cleanup(()=>{
                    state.close();
                    statuses.close();
                    manifests.close();
                    loader?.close();
                    this.#renderer?.close(false);
                    this.#renderer=undefined;
                    this.#camera=undefined;
                    this.#assetWarning="";
                    this.#status=undefined;
                    this.stats.stateBytes=this.stats.stateKbps=this.stats.mediaKbps=this.stats.assetBytes=this.#lastBytes=0;
                    this.#since=performance.now();
                });
                session.spawn(async()=>{
                    try{
                        for await(const snapshot of statuses){
                            if(session.abort.aborted)return;
                            this.#status=snapshot.value;
                        }
                    }catch{
                        if(!session.abort.aborted)this.#status=undefined;
                    }finally{statuses.close();}
                });
                session.spawn(async()=>{
                    try{
                        for await(const {value:manifest} of manifests){
                            if(session.abort.aborted)return;
                            if(this.manifest && manifest.revision<=this.manifest.revision)continue;
                            loader?.close();
                            this.#renderer?.close(false);
                            const camera=new CameraController(manifest);
                            this.#camera=camera;
                            this.#message="Waiting for keyframe…";
                            this.#assetWarning="";
                            const renderer=options.canvas?new StageRenderer(camera,options.canvas):undefined;
                            this.#renderer=renderer;
                            const assets=new AssetLoader(active,manifest,n=>{this.stats.assetBytes+=n;});
                            loader=assets;
                            session.spawn(()=>assets.stream(async(id,loaded)=>{
                                await renderer?.setAsset(id,loaded);
                            },(id,error)=>{
                                console.warn("Stage asset unavailable",id,error);
                                this.#assetWarning=manifest.assets[id].kind==="spz"?"Splats unavailable · mesh view":"Some geometry unavailable";
                            }));
                        }
                    }catch(error){
                        if(!session.abort.aborted){
                            console.warn("Stage manifest unavailable",error);
                            this.#message="Invalid or unavailable manifest";
                            state.close();
                        }
                    }finally{manifests.close();}
                });
                session.spawn(async()=>{
                    let current:bigint|undefined;
                    try{
                        for(;;){
                            const frame=await state.readFrame();
                            if(session.abort.aborted)return;
                            if(!frame){this.#message="State offline";return;}
                            this.stats.stateBytes+=frame.payload.byteLength;
                            this.sample();
                            const camera=this.#camera;
                            if(!camera)continue;
                            // Skip a group that beats its manifest. Only frame zero can restart playback.
                            if(frame.frame!==0 && current!==frame.group)continue;
                            try{
                                const decoded=decodeState(frame.payload);
                                if(decoded.keyframe!==(frame.frame===0) || !camera.apply(decoded))throw new Error("Missing matching keyframe");
                                current=frame.group;
                                this.#message="";
                            }catch{
                                camera.invalidateGroup();
                                current=undefined;
                                this.#message="Waiting for keyframe…";
                            }
                        }
                    }catch{
                        if(!session.abort.aborted)this.#message="State offline";
                    }finally{state.close();}
                });
            });
        });
    }
    get manifest():Manifest|undefined{return this.#camera?.manifest;}
    get camera(){return this.#camera;}
    get renderer(){return this.#renderer;}
    get status(){return this.#status;}
    get ready(){return !!this.#camera?.ready;}
    get message(){return this.#renderer?.warning || this.#message || this.#assetWarning;}
    sample(now=performance.now()){
        const elapsed=now-this.#since;
        if(elapsed>=1000){
            this.stats.stateKbps=8*(this.stats.stateBytes-this.#lastBytes)/elapsed;
            this.#lastBytes=this.stats.stateBytes;
            this.#since=now;
        }
        return this.stats;
    }
    close(){
        this.#renderer?.close();
        this.#effects.close();
    }
}
export default Stage;

package org.originai.benchmark;

import android.app.Activity;
import android.app.ActivityManager;
import android.app.AlertDialog;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Intent;
import android.os.Build;
import android.os.Bundle;
import android.os.Debug;
import android.util.AtomicFile;
import android.util.Log;
import android.view.WindowManager;
import android.widget.*;
import org.json.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.concurrent.*;

public final class MainActivity extends Activity {
    static final int[] POPULATIONS={5,100,1000,10000,100000,1,64,8,4,12,21,2,3,6};
    static final long SEED=12345;
    static final String TAG="OriginAIBench";
    static native String runNative(int population,int days,int budget,long seed,int recordLimit,int settlementAutonomy,Object callback);
    private static final ExecutorService executor=Executors.newSingleThreadExecutor();
    private volatile boolean destroyed;
    private RunControl active;
    private Spinner population;
    private CheckBox reserve,settlementAutonomy;
    private EditText days,budget;
    private TextView status,report;
    private Button run,cancel,copy,share;
    private String lastReport="";
    private AtomicFile reportFile;
    private String nativeError;

    public final class RunControl {
        volatile boolean cancelled;
        final boolean automated;
        final String runId;
        RunControl(boolean automated){
            this.automated=automated;
            String id=getIntent().getStringExtra("originai_benchmark_run_id");
            this.runId=id!=null&&id.matches("[0-9a-f]{32}")?id:"manual";
        }
        public boolean shouldCancel(){return cancelled;}
        public void onProgress(int completed,int pending,int inProgress,long calls,long work){
            runOnUiThread(()->{
                if(!destroyed&&active==this)
                    status.setText("Completed day "+completed+" • remaining "+pending+
                        " • partial day "+inProgress+"\n"+calls+" bounded calls • "+work+" work units");
            });
        }
    }
    private int dp(int n){return Math.round(n*getResources().getDisplayMetrics().density);}
    private TextView text(LinearLayout root,String value,int sp){
        TextView t=new TextView(this);t.setText(value);t.setTextSize(sp);t.setPadding(0,dp(8),0,dp(4));root.addView(t);return t;
    }
    private EditText number(LinearLayout root,String label,String value){
        text(root,label,15); EditText t=new EditText(this);t.setSingleLine(true);
        t.setInputType(android.text.InputType.TYPE_CLASS_NUMBER);t.setText(value);root.addView(t);return t;
    }
    private Button button(LinearLayout root,String title,Runnable action){
        Button b=new Button(this);b.setText(title);b.setOnClickListener(v->action.run());root.addView(b);return b;
    }
    @Override public void onCreate(Bundle saved){
        super.onCreate(saved);
        try{System.loadLibrary("originai");System.loadLibrary("originai_benchmark");}
        catch(UnsatisfiedLinkError e){nativeError=e.toString();}
        reportFile=new AtomicFile(new File(getFilesDir(),"last-benchmark.json"));
        ScrollView scroll=new ScrollView(this);LinearLayout root=new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);root.setPadding(dp(16),dp(12),dp(16),dp(24));
        scroll.addView(root);setContentView(scroll);
        text(root,"OriginAI • ABI 20 native benchmark • OAI21D",25);
        text(root,"Offline engine benchmark only. No rendering or FPS measurement. One worker; deterministic seed 12345. RSS is the app process lifetime high-water mark; restart the app process for a clean comparison.",14);
        text(root,"Shared-world scenario",16);
        population=new Spinner(this);String[] labels={"5 — canonical founders","100 — synthetic","1,000 — synthetic","10,000 — synthetic","100,000 — stretch (may exhaust RAM)","Coastal inundation check — fixed synthetic event","Medical aid check — fixed synthetic caregivers","Autonomous barter check — fixed synthetic exchange","Communal ration check — reserved synthetic stock","Finite shelter check — built synthetic shelter","Survey method diffusion check — synthetic research and migration","Observed demand cargo check — synthetic local delivery","Work proficiency check — actual workshop practice","Soil care check — paired synthetic crops and compost"};
        ArrayAdapter<String> adapter=new ArrayAdapter<>(this,android.R.layout.simple_spinner_item,labels);
        adapter.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item);
        population.setAdapter(adapter);population.setSelection(2);root.addView(population);
        reserve=new CheckBox(this);
        reserve.setText("Synthetic evidence reserve: up to 110,000 lifetime records (living and initial cap unchanged at 100,000)");
        reserve.setEnabled(false);root.addView(reserve);
        population.setOnItemSelectedListener(new android.widget.AdapterView.OnItemSelectedListener(){
            public void onItemSelected(android.widget.AdapterView<?> parent,android.view.View v,int pos,long id){
                if(pos!=4)reserve.setChecked(false);
                reserve.setEnabled(active==null&&pos==4);
                if(days!=null)days.setEnabled(active==null&&pos<5);
                if(settlementAutonomy!=null){
                    if(pos>=5)settlementAutonomy.setChecked(false);
                    settlementAutonomy.setEnabled(active==null&&pos<5);
                }
            }
            public void onNothingSelected(android.widget.AdapterView<?> parent){reserve.setChecked(false);reserve.setEnabled(false);}
        });
        text(root,"Persistence: OAI21D compact dictionary (spatial 20)",16);
        settlementAutonomy=new CheckBox(this);
        settlementAutonomy.setText("Enable autonomous settlement founding and local joining (NPC choices remain independent)");
        root.addView(settlementAutonomy);
        days=number(root,"Simulation days (1–365)","10");budget=number(root,"Work units per call (256–65,536)","4096");
        run=button(root,"Run benchmark",()->{
            try{
                int p=POPULATIONS[population.getSelectedItemPosition()];
                // The coastal check discovers the fixed seed7 storm day (<=20)
                // during native initialization rather than taking user days.
                int d=(p==1||p==64||p==8||p==4||p==12||p==21||p==2||p==3||p==6)?1:Integer.parseInt(days.getText().toString()),b=Integer.parseInt(budget.getText().toString());
                if(d<1||d>365||b<256||b>65536)throw new NumberFormatException();
                int recordLimit=p==100000&&reserve.isChecked()?110000:0;
                int autonomy=p!=1&&p!=64&&p!=8&&p!=4&&p!=12&&p!=21&&p!=2&&p!=3&&p!=6&&settlementAutonomy.isChecked()?1:0;
                if(p==100000)new AlertDialog.Builder(this).setTitle("Stretch scenario").setMessage("May take a long time or exhaust available memory. The OS may terminate this app. Start with 1,000 or 10,000 on low-memory devices. The optional reserve raises the lifetime record limit only; it does not guarantee a longer successful simulation or save.").setNegativeButton("Cancel",null).setPositiveButton("Continue",(dialog,w)->start(p,d,b,recordLimit,autonomy,false)).show();
                else start(p,d,b,recordLimit,autonomy,false);
            }catch(NumberFormatException e){status.setText("Enter days 1–365 and work units 256–65,536.");}
        });
        cancel=button(root,"Cancel after current bounded operation",()->{if(active!=null){active.cancelled=true;status.setText("Cancellation requested…");}});
        status=text(root,nativeError==null?"Ready":"Could not load native libraries: "+nativeError,15);
        text(root,"Last report (JSON)",18);
        report=text(root,"No saved report",12);report.setTextIsSelectable(true);
        copy=button(root,"Copy report",()->{
            ClipboardManager c=(ClipboardManager)getSystemService(CLIPBOARD_SERVICE);
            c.setPrimaryClip(ClipData.newPlainText("OriginAI benchmark JSON",lastReport));
            Toast.makeText(this,"Copied benchmark JSON",Toast.LENGTH_SHORT).show();
        });
        share=button(root,"Share report",()->{
            Intent send=new Intent(Intent.ACTION_SEND);send.setType("text/plain");send.putExtra(Intent.EXTRA_TEXT,lastReport);
            try{startActivity(Intent.createChooser(send,"Share benchmark JSON"));}catch(android.content.ActivityNotFoundException e){status.setText("No sharing app available; use Copy.");}
        });
        loadPrevious();controls(false);
        if(getIntent().getBooleanExtra("originai_benchmark_autorun",false)){
            String fixture=getIntent().getStringExtra("originai_benchmark_scenario");
            if("coastal".equals(fixture))start(1,1,4096,0,0,true);
            else if("medical".equals(fixture))start(64,1,4096,0,0,true);
            else if("barter".equals(fixture))start(8,1,4096,0,0,true);
            else if("ration".equals(fixture))start(4,1,4096,0,0,true);
            else if("shelter".equals(fixture))start(12,1,4096,0,0,true);
            else if("diffusion".equals(fixture))start(21,1,4096,0,0,true);
            else if("demand".equals(fixture))start(2,1,4096,0,0,true);
            else if("proficiency".equals(fixture))start(3,1,4096,0,0,true);
            else if("soil".equals(fixture))start(6,1,4096,0,0,true);
            else start(1000,2,4096,0,0,true);
        }
    }
    private void loadPrevious(){
        try(FileInputStream in=reportFile.openRead()){
            ByteArrayOutputStream out=new ByteArrayOutputStream();byte[] buf=new byte[4096];int n;
            while((n=in.read(buf))!=-1){if(out.size()+n>65536)return;out.write(buf,0,n);}
            lastReport=new JSONObject(new String(out.toByteArray(),StandardCharsets.UTF_8)).toString(2);
            report.setText(lastReport);
        }catch(IOException|JSONException ignored){/* missing/corrupt old report never invalidates new run */}
    }
    private void controls(boolean running){
        run.setEnabled(!running&&nativeError==null);cancel.setEnabled(running);
        population.setEnabled(!running);days.setEnabled(!running&&population.getSelectedItemPosition()<5);budget.setEnabled(!running);reserve.setEnabled(!running&&population.getSelectedItemPosition()==4);settlementAutonomy.setEnabled(!running&&population.getSelectedItemPosition()<5);
        copy.setEnabled(!running&&!lastReport.isEmpty());share.setEnabled(!running&&!lastReport.isEmpty());
        if(running)getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        else getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
    }
    private JSONObject deviceInfo() throws JSONException {
        ActivityManager m=(ActivityManager)getSystemService(ACTIVITY_SERVICE);
        ActivityManager.MemoryInfo info=new ActivityManager.MemoryInfo();m.getMemoryInfo(info);
        JSONObject d=new JSONObject();d.put("manufacturer",Build.MANUFACTURER);d.put("model",Build.MODEL);
        d.put("android_release",Build.VERSION.RELEASE);d.put("api",Build.VERSION.SDK_INT);
        JSONArray abis=new JSONArray();for(String abi:Build.SUPPORTED_ABIS)abis.put(abi);
        d.put("supported_abis",abis);d.put("total_ram_bytes",info.totalMem);d.put("available_ram_bytes",info.availMem);
        d.put("low_memory",info.lowMemory);d.put("app_memory_class_mib",m.getMemoryClass());
        d.put("native_heap_allocated_bytes_after",Debug.getNativeHeapAllocatedSize());return d;
    }
    // Android logcat has a ~4 KiB record cap; preserve exact report bytes
    // in checksummed, bounded base64 fragments with the same launch nonce.
    private boolean logAutomatedReport(JSONObject result,String nonce){
        byte[] bytes=result.toString().getBytes(StandardCharsets.UTF_8);
        if(bytes.length>65536)return false;
        try{
            byte[] digest=java.security.MessageDigest.getInstance("SHA-256").digest(bytes);
            StringBuilder hex=new StringBuilder(64);
            for(byte b:digest){int v=b&255;hex.append("0123456789abcdef".charAt(v>>>4)).append("0123456789abcdef".charAt(v&15));}
            String encoded=android.util.Base64.encodeToString(bytes,android.util.Base64.NO_WRAP);
            int width=1800,total=(encoded.length()+width-1)/width;
            for(int i=0;i<total;i++){
                Log.i(TAG,"ORIGINAI_BENCHMARK_REPORT_PART run_id="+nonce+" index="+(i+1)+"/"+total+" sha256="+hex+" data="+encoded.substring(i*width,Math.min(encoded.length(),(i+1)*width)));
            }
            return true;
        }catch(java.security.NoSuchAlgorithmException ex){return false;}
    }
    private void start(int p,int d,int b,int recordLimit,int autonomy,boolean automated){
        if(active!=null||destroyed)return;
        RunControl control=new RunControl(automated);active=control;controls(true);
        status.setText("Initializing shared world…");
        executor.execute(()->{
            JSONObject result;
            try{
                if(nativeError!=null)throw new IllegalStateException(nativeError);
                result=new JSONObject(runNative(p,d,b,SEED,recordLimit,autonomy,control));
            }catch(Exception|LinkageError e){
                result=new JSONObject();
                try{result.put("schema","originai.android.benchmark.v1");result.put("status","error");result.put("stage","java_or_jni");result.put("error",e.toString());}catch(JSONException impossible){}
            }
            try{result.put("device",deviceInfo());}catch(Exception ignored){}
            String writeError="";
            FileOutputStream out=null;
            try{out=reportFile.startWrite();out.write(result.toString().getBytes(StandardCharsets.UTF_8));reportFile.finishWrite(out);out=null;}
            catch(IOException e){if(out!=null)reportFile.failWrite(out);writeError=" (report could not be saved)";}
            if(automated){
                try{result.put("run_id",control.runId);}catch(JSONException impossible){}
                boolean reportLogged=logAutomatedReport(result,control.runId);
                JSONObject pop=result.optJSONObject("population");
                JSONObject execution=result.optJSONObject("execution");
                boolean scenarioOk=p==1?
                    "synthetic_coastal_inundation".equals(result.optString("scenario"))&&
                    result.optInt("population_initial")==1&&result.optInt("inundation_record_count")==1&&
                    result.optJSONObject("coastal_inundation")!=null&&result.optJSONObject("coastal_inundation").optBoolean("food_conserved"):
                    p==64?"synthetic_medical_aid".equals(result.optString("scenario"))&&
                        result.optInt("population_initial")==76&&result.optJSONObject("medical_aid")!=null&&
                        result.optJSONObject("medical_aid").optLong("total")>0&&result.optJSONObject("medical_aid_event")!=null:
                    p==8?"synthetic_autonomous_barter".equals(result.optString("scenario"))&&
                        result.optInt("population_initial")==8&&result.optJSONObject("auto_barter")!=null&&
                        result.optJSONObject("auto_barter").optInt("accepted")==1&&result.optJSONObject("autonomous_barter_offer")!=null&&
                        result.optJSONObject("autonomous_barter_offer").optBoolean("resources_conserved"):
                    p==4?"synthetic_communal_ration".equals(result.optString("scenario"))&&
                        result.optInt("population_initial")==4&&result.optJSONObject("ration")!=null&&
                        result.optJSONObject("ration").optInt("enabled")==1&&result.optJSONObject("communal_ration_event")!=null&&
                        result.optJSONObject("communal_ration_event").optBoolean("reserve_conserved"):
                    p==12?"synthetic_finite_shelter".equals(result.optString("scenario"))&&
                        result.optJSONObject("finite_shelter")!=null&&result.optJSONObject("finite_shelter").optInt("enabled")==1&&
                        result.optJSONObject("finite_shelter").optLong("total_protected_days")==12&&result.optJSONObject("finite_shelter_site")!=null&&
                        result.optJSONObject("finite_shelter_site").optBoolean("unique_claims_within_capacity"):
                    p==21?"synthetic_survey_diffusion".equals(result.optString("scenario"))&&
                        result.optJSONObject("survey_diffusion")!=null&&result.optJSONObject("survey_diffusion").optInt("enabled")==1&&
                        result.optJSONObject("survey_diffusion").optInt("adopted")==1&&result.optJSONObject("survey_diffusion_site")!=null&&
                        result.optJSONObject("survey_diffusion_site").optBoolean("material_conserved"):
                    p==2?"synthetic_observed_demand_cargo".equals(result.optString("scenario"))&&
                        result.optJSONObject("demand_cargo")!=null&&result.optJSONObject("demand_cargo").optInt("delivered")==1&&
                        result.optJSONObject("observed_demand_delivery")!=null&&result.optJSONObject("observed_demand_delivery").optBoolean("matching_task_credit"):
                    p==3?"synthetic_work_proficiency".equals(result.optString("scenario"))&&
                        result.optJSONObject("work_proficiency")!=null&&result.optJSONObject("work_proficiency").optInt("enabled")==1&&
                        result.optJSONObject("work_proficiency_comparison")!=null&&result.optJSONObject("work_proficiency_comparison").optBoolean("same_inputs_cost_and_outputs"):
                    p==6?"synthetic_soil_care".equals(result.optString("scenario"))&&
                        result.optJSONObject("soil_care")!=null&&result.optJSONObject("soil_care").optInt("enabled")==1&&
                        result.optJSONObject("soil_comparison")!=null&&result.optJSONObject("soil_comparison").optBoolean("material_conserved"):
                    result.optInt("population_initial")==1000&&result.optInt("requested_days")==2;
                boolean ok=reportLogged&&"passed".equals(result.optString("status"))&&scenarioOk&&pop!=null&&
                    pop.optInt("completed_day")==result.optInt("requested_days")&&execution!=null&&execution.optInt("workers")==1&&
                    result.optInt("abi_version")==20&&result.optInt("requested_record_limit",-1)==0&&
                    result.optInt("persistence_format_version")==21&&"OAI21D".equals(result.optString("persistence_format"))&&
                    result.optInt("settlement_autonomy_enabled",-1)==0&&result.optBoolean("lifecycle_save_load_equal")&&
                    result.optBoolean("inundation_save_load_equal")&&result.optBoolean("medical_aid_save_load_equal")&&result.optBoolean("auto_barter_save_load_equal")&&result.optBoolean("ration_save_load_equal")&&result.optBoolean("finite_shelter_save_load_equal")&&result.optBoolean("survey_diffusion_save_load_equal")&&result.optBoolean("demand_cargo_save_load_equal")&&result.optBoolean("work_proficiency_save_load_equal")&&result.optBoolean("soil_save_load_equal")&&result.optBoolean("save_load_hash_equal");
                Log.i(TAG,(ok?"ORIGINAI_BENCHMARK_OK":"ORIGINAI_BENCHMARK_FAIL")+" run_id="+control.runId+" abi="+result.optString("abi")+" hash="+result.optString("state_hash"));
            }
            final JSONObject finished=result;final String suffix=writeError;
            runOnUiThread(()->{
                if(destroyed||active!=control)return;
                active=null;try{lastReport=finished.toString(2);}catch(JSONException e){lastReport=finished.toString();}
                report.setText(lastReport);status.setText("Status: "+finished.optString("status")+" • "+finished.optString("stage")+suffix);controls(false);
            });
        });
    }
    @Override protected void onStop(){super.onStop();if(active!=null)active.cancelled=true;}
    @Override protected void onDestroy(){destroyed=true;if(active!=null)active.cancelled=true;super.onDestroy();}
}

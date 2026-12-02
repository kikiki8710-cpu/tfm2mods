// 모든 함수를 디컴파일해 한 파일로 쓴다 (2026-12-02 · 협곡 바깥 dll 정적 분석용 · 읽기 전용)
// 사용(헤드리스 postScript): DumpDecomp.java <출력 파일>
// 함수마다 "//==== FUNC <RVA> <이름> size=<바이트>" 머리줄 뒤에 C 코드.
import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.*;
import ghidra.program.model.listing.*;
import java.io.*;
import java.nio.charset.StandardCharsets;

public class DumpDecomp extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        String out = args.length > 0 ? args[0] : "decomp_all.c";
        DecompInterface di = new DecompInterface();
        DecompileOptions opt = new DecompileOptions();
        di.setOptions(opt);
        di.toggleCCode(true);
        di.toggleSyntaxTree(false);
        di.setSimplificationStyle("decompile");
        di.openProgram(currentProgram);
        long base = currentProgram.getImageBase().getOffset();
        FunctionIterator it = currentProgram.getFunctionManager().getFunctions(true);
        int n = 0, fail = 0;
        try (Writer w = new BufferedWriter(new OutputStreamWriter(new FileOutputStream(out), StandardCharsets.UTF_8))) {
            while (it.hasNext() && !monitor.isCancelled()) {
                Function f = it.next();
                long rva = f.getEntryPoint().getOffset() - base;
                w.write(String.format("//==== FUNC %x %s size=%d\n", rva, f.getName(), f.getBody().getNumAddresses()));
                DecompileResults r = di.decompileFunction(f, 60, monitor);
                if (r != null && r.decompileCompleted() && r.getDecompiledFunction() != null) {
                    w.write(r.getDecompiledFunction().getC());
                } else {
                    w.write("// 디컴파일 실패: " + (r == null ? "null" : r.getErrorMessage()) + "\n");
                    fail++;
                }
                w.write("\n");
                n++;
                if (n % 500 == 0) println("디컴 " + n + " (실패 " + fail + ")");
            }
        }
        di.dispose();
        println("완료: 함수 " + n + " · 실패 " + fail + " → " + out);
    }
}

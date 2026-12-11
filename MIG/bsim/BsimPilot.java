// BSim 시범: currentProgram(신) 과 프로젝트 안 다른 프로그램(구)의 지정 함수들 BSim 벡터를 만들어
// 신 함수마다 구 함수 top-3 유사도를 TSV 로 쓴다. 인자: <작업폴더> <구 프로그램 이름> <신목록> <구목록>
//@category TFM2

import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.concurrent.*;

import generic.jar.ResourceFile;
import generic.lsh.vector.*;
import ghidra.app.cmd.disassemble.DisassembleCommand;
import ghidra.app.cmd.function.CreateFunctionCmd;
import ghidra.app.decompiler.*;
import ghidra.app.decompiler.signature.SignatureResult;
import ghidra.app.script.GhidraScript;
import ghidra.features.bsim.query.GenSignatures;
import ghidra.framework.model.DomainFile;
import ghidra.program.model.address.Address;
import ghidra.program.model.lang.LanguageID;
import ghidra.program.model.listing.*;
import ghidra.util.task.TaskMonitor;
import ghidra.util.xml.SpecXmlUtils;
import ghidra.xml.NonThreadedXmlPullParserImpl;
import ghidra.xml.XmlPullParser;

public class BsimPilot extends GhidraScript {
	LSHVectorFactory vf;

	@Override
	protected void run() throws Exception {
		String[] a = getScriptArgs();
		String dir = a[0];
		DomainFile df = state.getProject().getProjectData().getRootFolder().getFile(a[1]);
		Program other = (Program) df.getDomainObject(this, false, false, monitor);
		vf = new WeightedLSHCosineVectorFactory();
		LanguageID id = currentProgram.getLanguageID();
		ResourceFile wf = GenSignatures.getWeightsFile(id, id);
		try (InputStream in = wf.getInputStream()) {
			XmlPullParser p = new NonThreadedXmlPullParserImpl(in, "w", SpecXmlUtils.getXmlHandler(), false);
			vf.readWeights(p);
		}
		println("weights = " + wf);
		long t0 = System.currentTimeMillis();
		Map<Long, LSHVector> vNew = vecs(currentProgram, dir + "/" + a[2], true);
		println("new vectors " + vNew.size() + " in " + (System.currentTimeMillis() - t0) / 1000 + "s");
		int tx = other.startTransaction("bsim-fn");
		Map<Long, LSHVector> vOld;
		try {
			vOld = vecs(other, dir + "/" + a[3], false);
		}
		finally {
			other.endTransaction(tx, true);
		}
		println("old vectors " + vOld.size() + " in " + (System.currentTimeMillis() - t0) / 1000 + "s");
		// 비교
		Long[] oldKeys = vOld.keySet().toArray(new Long[0]);
		try (PrintWriter w = new PrintWriter(new FileWriter(dir + "/bsim_out.tsv"))) {
			w.println("new\tnlen\told1\tsim1\tsig1\told2\tsim2\told3\tsim3");
			VectorCompare vc = new VectorCompare();
			for (Map.Entry<Long, LSHVector> e : vNew.entrySet()) {
				LSHVector vn = e.getValue();
				long[] bk = new long[3];
				double[] bs = { -1, -1, -1 };
				double sig1 = 0;
				for (Long ko : oldKeys) {
					LSHVector vo = vOld.get(ko);
					double s = vn.compare(vo, vc);
					if (s > bs[2]) {
						int i = 2;
						while (i > 0 && s > bs[i - 1]) {
							bs[i] = bs[i - 1];
							bk[i] = bk[i - 1];
							i--;
						}
						bs[i] = s;
						bk[i] = ko;
						if (i == 0) {
							sig1 = vf.calculateSignificance(vc);
						}
					}
				}
				w.printf("%x\t%d\t%x\t%.4f\t%.2f\t%x\t%.4f\t%x\t%.4f%n", e.getKey(), vn.numEntries(),
					bk[0], bs[0], sig1, bk[1], bs[1], bk[2], bs[2]);
			}
		}
		other.release(this);
		println("done " + (System.currentTimeMillis() - t0) / 1000 + "s");
	}

	Map<Long, LSHVector> vecs(Program prog, String listPath, boolean isCurrent) throws Exception {
		List<String> lines = Files.readAllLines(Paths.get(listPath));
		Address base = prog.getImageBase();
		FunctionManager fm = prog.getFunctionManager();
		List<Long> rvas = new ArrayList<>();
		int made = 0, fail = 0;
		for (String l : lines) {
			l = l.trim();
			if (l.isEmpty()) continue;
			long rva = Long.parseLong(l, 16);
			rvas.add(rva);
			Address ad = base.add(rva);
			if (fm.getFunctionAt(ad) == null) {
				new DisassembleCommand(ad, null, true).applyTo(prog, TaskMonitor.DUMMY);
			}
		}
		for (long rva : rvas) {
			Address ad = base.add(rva);
			if (fm.getFunctionAt(ad) == null) {
				if (new CreateFunctionCmd(ad).applyTo(prog, TaskMonitor.DUMMY)) made++; else fail++;
			}
		}
		println(prog.getName() + ": functions created " + made + " failed " + fail);
		ConcurrentHashMap<Long, LSHVector> out = new ConcurrentHashMap<>();
		int nth = 8;
		ExecutorService ex = Executors.newFixedThreadPool(nth);
		List<List<Long>> parts = new ArrayList<>();
		for (int i = 0; i < nth; i++) parts.add(new ArrayList<>());
		for (int i = 0; i < rvas.size(); i++) parts.get(i % nth).add(rvas.get(i));
		List<Future<?>> fs = new ArrayList<>();
		for (List<Long> part : parts) {
			fs.add(ex.submit(() -> {
				DecompInterface di = new DecompInterface();
				di.setOptions(new DecompileOptions());
				di.toggleSyntaxTree(false);
				di.setSignatureSettings(vf.getSettings());
				di.openProgram(prog);
				for (long rva : part) {
					Function f = fm.getFunctionAt(base.add(rva));
					if (f == null) continue;
					try {
						SignatureResult r = di.generateSignatures(f, false, 60, TaskMonitor.DUMMY);
						if (r != null && r.features != null && r.features.length > 0)
							out.put(rva, vf.buildVector(r.features));
					}
					catch (Exception e) {
						// skip
					}
				}
				di.dispose();
			}));
		}
		for (Future<?> f : fs) f.get();
		ex.shutdown();
		return new TreeMap<>(out);
	}
}

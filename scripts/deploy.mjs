import fs from "node:fs";
import path from "node:path";
import crypto from "node:crypto";
import { fileURLToPath } from "node:url";
import {
  Keypair,
  TransactionBuilder,
  BASE_FEE,
  Operation,
  Address,
  rpc,
} from "@stellar/stellar-sdk";
import { submitAndWait } from "./lib/submit.mjs";
import { RPC_URL, NETWORK_PASSPHRASE, NETWORK } from "./lib/config.mjs";

const __dirname = path.dirname(fileURLToPath(import.meta.url));

const server = new rpc.Server(RPC_URL);
const deployerSecret = process.env.DEPLOYER_SECRET;
const wasmPath = process.argv[2];
const contractName = process.argv[3] ?? "contract";

// Optional: --out <path> writes the JSON record to a file instead of stdout.
const outFlagIdx = process.argv.indexOf("--out");
const outPath = outFlagIdx !== -1 ? process.argv[outFlagIdx + 1] : null;

if (!deployerSecret || !wasmPath) {
  process.stderr.write(
    "Usage: DEPLOYER_SECRET=S... node deploy.mjs <wasm-path> [name] [--out <file>]\n",
  );
  process.exit(1);
}

const kp = Keypair.fromSecret(deployerSecret);

async function main() {
  const wasmBuffer = fs.readFileSync(path.resolve(process.cwd(), wasmPath));

  const account = await server.getAccount(kp.publicKey());

  // 1. Upload the contract WASM, get its hash.
  const uploadTx = new TransactionBuilder(account, {
    fee: BASE_FEE,
    networkPassphrase: NETWORK_PASSPHRASE,
  })
    .addOperation(Operation.uploadContractWasm({ wasm: wasmBuffer }))
    .setTimeout(60)
    .build();

  const { getResult: uploadResult } = await submitAndWait(server, kp, uploadTx);
  const wasmHash = uploadResult.returnValue.bytes();
  const wasmHashHex = wasmHash.toString("hex");
  process.stderr.write(`[${contractName}] wasm uploaded, hash: ${wasmHashHex}\n`);

  // 2. Create the contract instance from that wasm hash.
  const account2 = await server.getAccount(kp.publicKey());
  const createTx = new TransactionBuilder(account2, {
    fee: BASE_FEE,
    networkPassphrase: NETWORK_PASSPHRASE,
  })
    .addOperation(
      Operation.createCustomContract({
        address: new Address(kp.publicKey()),
        wasmHash,
        salt: crypto.randomBytes(32),
      }),
    )
    .setTimeout(60)
    .build();

  const { getResult: createResult } = await submitAndWait(server, kp, createTx);
  const contractAddress = Address.fromScAddress(
    createResult.returnValue.address(),
  ).toString();

  process.stderr.write(`[${contractName}] deployed at: ${contractAddress}\n`);

  const ledger = (await server.getLatestLedger()).sequence;

  // Output record schema:
  // - wasmHash is lower-case hex, not the StrKey ("contract hash") format
  //   that `stellar contract` subcommands expect on the CLI. Convert with
  //   e.g. `StrKey.encodeContractWasmHash(Buffer.from(wasmHash, "hex"))`
  //   if a command needs the StrKey form.
  // - This schema (contractName, contractAddress, wasmHash, network,
  //   rpcUrl, ledger) is specific to this script. The `make deploy-*`
  //   targets in the Makefile write a smaller, differently-shaped record
  //   (contractName, contractAddress, network only, no wasmHash) to the
  //   same deployments/<network>/<contract>.json path — the two are not
  //   interchangeable.
  // NOTE: `wasmHash` here is a plain hex string, not the StrKey ("contract
  // hash") format some `stellar contract` CLI subcommands expect as input.
  // Convert with e.g. `StrKey.encodeContract(Buffer.from(wasmHashHex, "hex"))`
  // from @stellar/stellar-sdk if a StrKey-formatted hash is needed.
  //
  // This schema differs from the JSON record written by the Makefile's
  // `deploy-*` targets (see Makefile), which only include `contractName`,
  // `contractAddress`, and `network` and omit the wasm hash entirely.
  const record = {
    contractName,
    contractAddress,
    wasmHash: wasmHashHex,
    network: NETWORK,
    rpcUrl: RPC_URL,
    ledger,
  };

  const json = JSON.stringify(record, null, 2) + "\n";
  if (outPath) {
    fs.mkdirSync(path.dirname(path.resolve(process.cwd(), outPath)), {
      recursive: true,
    });
    fs.writeFileSync(path.resolve(process.cwd(), outPath), json);
    process.stderr.write(`[${contractName}] record written to ${outPath}\n`);
  } else {
    process.stdout.write(json);
  }

  return contractAddress;
}

main().catch((err) => {
  process.stderr.write(String(err) + "\n");
  process.exit(1);
});

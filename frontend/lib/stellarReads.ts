'use client';
/**
 * lib/stellarReads.ts
 *
 * Client-side, read-only chain queries (public RPC + Horizon). These replace
 * the former Next.js API routes so the app can be deployed as a fully static
 * site (Cloudflare Pages). Everything here is public data — no secrets.
 *
 * Contract addresses default to the live VaultConnect testnet deployment so
 * the static build works even if NEXT_PUBLIC_* env vars aren't set.
 */
import {
  SorobanRpc,
  Contract,
  Account,
  TransactionBuilder,
  Networks,
  scValToNative,
} from '@stellar/stellar-sdk';

const RPC = process.env.NEXT_PUBLIC_SOROBAN_RPC_URL || 'https://soroban-testnet.stellar.org';
const HORIZON = process.env.NEXT_PUBLIC_HORIZON_URL || 'https://horizon-testnet.stellar.org';
const POOL = process.env.NEXT_PUBLIC_POOL_CONTRACT_ADDRESS || 'CD24SHZ3GI47CO4TCDYJSW22ZZOJJY7HLFG65SEW5GO7QUSZWCP3EOGD';
const ISSUER = process.env.NEXT_PUBLIC_VCT_ISSUER || 'GAG2MJNDDC7HTRWR3C5NXJQTJ4PJ3QC2WB4HORBEW74I3IOK6QNW2DCH';

const DUMMY_SOURCE = 'GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF';
const XLM_PRICE_USD = 0.12;
const VCT_PRICE_USD = 0.05;

/** Read (vct_reserve, xlm_reserve) in raw stroops via a get_reserves simulation. */
async function getReservesRaw(): Promise<[string, string]> {
  if (!POOL) return ['0', '0'];
  const server = new SorobanRpc.Server(RPC);
  const contract = new Contract(POOL);
  const tx = new TransactionBuilder(new Account(DUMMY_SOURCE, '0'), {
    fee: '100',
    networkPassphrase: Networks.TESTNET,
  })
    .addOperation(contract.call('get_reserves'))
    .setTimeout(0)
    .build();

  const sim = await server.simulateTransaction(tx);
  if (SorobanRpc.Api.isSimulationSuccess(sim) && sim.result) {
    const native = scValToNative(sim.result.retval);
    if (Array.isArray(native) && native.length >= 2) {
      return [native[0].toString(), native[1].toString()];
    }
  }
  return ['0', '0'];
}

export async function fetchPrice() {
  try {
    const [vct, xlm] = await getReservesRaw();
    const ra = Number(vct);
    const rb = Number(xlm);
    const price = ra > 0 ? rb / ra : 0.05;
    return { price: price.toFixed(6), change24h: '0.00' };
  } catch {
    return { price: '0.050000', change24h: '0.00' };
  }
}

export async function fetchPoolStats() {
  try {
    const [vctReserve, xlmReserve] = await getReservesRaw();
    const xlmNum = Number(xlmReserve) / 1e7;
    const vctNum = Number(vctReserve) / 1e7;
    const tvl = (xlmNum * XLM_PRICE_USD + vctNum * VCT_PRICE_USD).toFixed(2);
    return { tvl, xlmReserve, vctReserve, volume24h: '0', apy: '12.5' };
  } catch {
    return { tvl: '0', xlmReserve: '0', vctReserve: '0', volume24h: '0', apy: '12.5' };
  }
}

export async function fetchEvents() {
  try {
    if (!POOL) return { events: [] };
    const server = new SorobanRpc.Server(RPC);
    const info = await server.getLatestLedger();
    const startLedger = Math.max(1, info.sequence - 8000);
    const res = await server.getEvents({
      startLedger,
      filters: [{ type: 'contract', contractIds: [POOL] }],
    });

    const events = (res.events || [])
      .map((ev) => {
        const topic = ev.topic.map((t) => scValToNative(t));
        const native = scValToNative(ev.value);
        const topicName = topic[0];
        // Contract events emit a single i128 (BigInt) value, not an array.
        let rawAmount: number;
        if (Array.isArray(native)) {
          rawAmount = Number(native[0]) / 1e7;
        } else if (typeof native === 'bigint' || typeof native === 'number') {
          rawAmount = Number(native) / 1e7;
        } else {
          rawAmount = 0;
        }
        const firstAmount = rawAmount.toString();
        let type = 'liquidity';
        if (topicName === 'swap') type = 'swap';
        else if (topicName === 'prov_cap') type = 'liquidity';
        else if (topicName === 'reclaim') type = 'liquidity';
        return {
          id: ev.id,
          type,
          from: topic[1] || 'Unknown',
          amount: firstAmount,
          txHash: (ev as any).txHash || (ev as any).transactionHash || '',
          ledger: ev.ledger,
          timestamp: ev.ledgerClosedAt || new Date().toISOString(),
        };
      })
      .reverse();

    return { events };
  } catch {
    return { events: [] };
  }
}

export async function fetchBalances(publicKey: string) {
  const empty = { vctBalance: '0', xlmBalance: '0', hasTrustline: false, vctLimit: '0' };
  try {
    const res = await fetch(`${HORIZON}/accounts/${publicKey}`);
    if (!res.ok) return empty;
    const account = await res.json();
    const balances: any[] = account.balances || [];
    const xlmEntry = balances.find((b) => b.asset_type === 'native');
    const vctEntry = balances.find((b) => b.asset_code === 'VCT' && b.asset_issuer === ISSUER);
    return {
      vctBalance: vctEntry?.balance ?? '0',
      xlmBalance: xlmEntry?.balance ?? '0',
      hasTrustline: !!vctEntry,
      vctLimit: vctEntry?.limit ?? '0',
    };
  } catch {
    return empty;
  }
}
